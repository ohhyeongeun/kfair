//! Unit and CLI integration tests for kfair-rs matching Python tests/.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use chrono::NaiveDate;
use tempfile::tempdir;

use kfair_rs::engines::audit::{build_audit_plan, get_layer_evidence_catalog};
use kfair_rs::engines::bom::analyze_supply_chain;
use kfair_rs::engines::crosswalk::{get_crosswalk, query_crosswalk};
use kfair_rs::engines::high_impact::evaluate_high_impact;
use kfair_rs::engines::matrix::{analyze_matrix_gaps, build_default_matrix, get_temple_structure};
use kfair_rs::engines::maturity::evaluate_maturity;
use kfair_rs::engines::scoring::{
    assess_risk, assess_risk_batch, calibrate_assessments, default_items_for_sector, score_to_tier,
};
use kfair_rs::engines::sectors::{get_all_sectors, get_sector_profile};
use kfair_rs::exporters::{
    build_excel_workbook_bytes, export_report_file, render_assessment_html,
    render_assessment_markdown,
};
use kfair_rs::models::{
    round_dp, AIServiceProfile, AIType, CellStatus, FinancialSector, HighImpactInput, KFairLayer,
    MaturityInput, MaturityLayerInput, ProviderRole, ReassessmentTriggersInput,
    RiskAssessmentInput, RiskTier, StabilityTriggersInput,
};
use kfair_rs::presets::{
    all_preset_assessments, preset_autonomous_trading_agent, preset_bank_credit_scoring,
    preset_calibration_pair, preset_matrix_conditional_launch, preset_maturity_sample,
    preset_supply_chain_drill,
};

#[test]
fn test_default_weight_budget_equals_100() {
    let items = default_items_for_sector(None, 0.7, 0.3);
    assert_eq!(items.len(), 16);
    let sum: f64 = items.iter().map(|i| i.max_weight).sum();
    assert_eq!(round_dp(sum, 2), 100.0);

    for sec in [
        FinancialSector::VirtualAsset,
        FinancialSector::Securities,
        FinancialSector::Fmi,
        FinancialSector::SuptechRegulator,
    ] {
        let sec_items = default_items_for_sector(Some(sec), 0.7, 0.3);
        let sec_sum: f64 = sec_items.iter().map(|i| i.max_weight).sum();
        assert_eq!(round_dp(sec_sum, 2), 100.0);
    }
}

#[test]
fn test_tier_thresholds_25_50_75() {
    let cases = [
        (0.0, RiskTier::Low),
        (24.99, RiskTier::Low),
        (25.0, RiskTier::Medium),
        (49.99, RiskTier::Medium),
        (50.0, RiskTier::High),
        (74.99, RiskTier::High),
        (75.0, RiskTier::Critical),
        (100.0, RiskTier::Critical),
    ];
    for (score, expected) in cases {
        assert_eq!(score_to_tier(score), expected, "score={score}");
    }
}

#[test]
fn test_high_impact_ai_auto_upgrades_low_score_to_high() {
    let items = default_items_for_sector(Some(FinancialSector::Banking), 0.3, 0.5);
    let inp = RiskAssessmentInput {
        service: AIServiceProfile {
            usecase_id: "AI-TEST-HI".into(),
            name: "Low-Score High-Impact Loan AI".into(),
            sector: FinancialSector::Banking,
            ai_type: AIType::Predictive,
            owner_department: "AI Business Division".into(),
            description: String::new(),
            weight_override_approved_by: None,
        },
        items,
        high_impact: HighImpactInput {
            customer_facing: true,
            developed_in_house_or_commissioned: true,
            in_statutory_domain: true,
            ai_dependency_high: true,
            covered_by_credit_info_act: true,
            ..Default::default()
        },
        stability_triggers: StabilityTriggersInput::default(),
        reassessment_triggers: ReassessmentTriggersInput::default(),
    };
    let res = assess_risk(&inp, None);
    assert!(res.residual_total < 25.0);
    assert_eq!(res.base_tier, RiskTier::Low);
    assert_eq!(res.final_tier, RiskTier::High);
    assert!(res.high_impact_result.is_high_impact);
    assert_eq!(res.high_impact_result.provider_role, ProviderRole::Both);
    assert!(res
        .high_impact_result
        .sector_law_substitutions
        .iter()
        .any(|s| s.contains("신용정보법")));
}

#[test]
fn test_stability_triggers_veto_to_critical() {
    let res = assess_risk(&preset_autonomous_trading_agent(), None);
    assert_eq!(res.final_tier, RiskTier::Critical);
    assert!(res.active_stability_triggers.len() >= 3);
}

#[test]
fn test_reassessment_12_month_expiry_trigger() {
    let mut inp = preset_bank_credit_scoring();
    inp.reassessment_triggers = ReassessmentTriggersInput {
        last_assessed_date: NaiveDate::from_ymd_opt(2025, 1, 1),
        expiry_months: 12,
        ..Default::default()
    };
    let res = assess_risk(&inp, NaiveDate::from_ymd_opt(2026, 6, 1));
    assert!(res
        .active_reassessment_triggers
        .iter()
        .any(|t| t.contains("시효 경과")));
}

#[test]
fn test_parallel_batch_assessment() {
    let inputs = all_preset_assessments();
    let results = assess_risk_batch(&inputs, None);
    assert_eq!(results.len(), 3);
    assert_eq!(results[0].service.usecase_id, "AI-BNK-001");
    assert_eq!(results[2].final_tier, RiskTier::Critical);
}

#[test]
fn test_two_line_calibration_additive_decomposition() {
    let (uc_id, first_line, second_line) = preset_calibration_pair();
    let report = calibrate_assessments(&uc_id, &first_line, &second_line);
    assert!(report.second_line_total > report.first_line_total);
    assert!(
        ((report.interpretation_gap_sum + report.mitigation_gap_sum) - report.total_score_gap)
            .abs()
            < 0.25
    );
    assert!(report.tier_mismatch);
}

#[test]
fn test_matrix_5x6_gap_analysis_and_temple() {
    let (uc_id, cells) = preset_matrix_conditional_launch();
    assert_eq!(cells.len(), 30);
    let report = analyze_matrix_gaps(&uc_id, &cells);
    assert_eq!(report.total_cells, 30);
    assert!(!report.pre_launch_blockers.is_empty());
    assert!(report.committee_resolution_draft.len() >= 2);

    let all_ready = build_default_matrix(CellStatus::Ready);
    let ok_rep = analyze_matrix_gaps("AI-READY", &all_ready);
    assert_eq!(ok_rep.readiness_pct, 100.0);
    assert!(ok_rep.pre_launch_blockers.is_empty());

    let temple = get_temple_structure();
    assert_eq!(temple.layers.len(), 5);
}

#[test]
fn test_crosswalk_bidirectional_search() {
    let all_rows = get_crosswalk();
    assert_eq!(all_rows.len(), 7);

    let nist_hits = query_crosswalk("MEASURE 2");
    assert!(!nist_hits.is_empty());
    assert!(nist_hits
        .iter()
        .any(|r| r.fsc_principle_ko.contains("신뢰성")));

    let fsb_hits = query_crosswalk("FSB 4대 취약점");
    assert_eq!(fsb_hits.len(), 1);
    assert!(fsb_hits[0].kfair_layers.iter().any(|l| l == "L5"));
}

#[test]
fn test_all_12_financial_sectors_present() {
    let sectors = get_all_sectors();
    assert_eq!(sectors.len(), 12);
    for sec in FinancialSector::ALL {
        let prof = get_sector_profile(sec);
        assert_eq!(prof.sector, sec.as_str());
        assert!(prof.top_risks.len() >= 3);
        assert!(prof.key_controls.len() >= 3);
    }
}

#[test]
fn test_supply_chain_3_ledger_reconciliation_and_spof() {
    let report = analyze_supply_chain(&preset_supply_chain_drill());
    assert!(report
        .reconciliation_findings
        .iter()
        .any(|f| f.category.contains("운영 미승인 변경")));
    assert!(report
        .reconciliation_findings
        .iter()
        .any(|f| f.category.contains("구성 누락")));
    assert!(report
        .reconciliation_findings
        .iter()
        .any(|f| f.category.contains("재위탁 불명")));
    assert!(!report.single_points_of_failure.is_empty());
    assert!(!report.mutable_alias_violations.is_empty());
    assert_eq!(report.resilience_drill_scenarios.len(), 6);
}

#[test]
fn test_audit_plan_and_evidence_catalog() {
    let ev = get_layer_evidence_catalog();
    assert_eq!(ev.len(), 5);

    for ai_type in AIType::ALL {
        let plan = build_audit_plan(ai_type, RiskTier::High, 5000, 0.05, 0.95);
        assert!(plan.hybrid_sampling_design.total_planned_cases > 0);
    }
}

#[test]
fn test_maturity_weakest_link_and_evidence_gating() {
    let rep = evaluate_maturity(&preset_maturity_sample());
    assert_eq!(rep.effective_level, 1);
    assert!(rep.weakest_layers.iter().any(|l| l == "L5"));
    assert!(!rep.evidence_debt_warnings.is_empty());
    assert_eq!(rep.roadmap_18m.len(), 4);
    assert_eq!(rep.board_kris.len(), 12);
    assert_eq!(rep.board_3slide_pack.len(), 3);

    let empty_claims = MaturityInput {
        organization_name: "Empty Org".into(),
        include_agentic_extension: false,
        layers: KFairLayer::ALL
            .into_iter()
            .map(|lyr| MaturityLayerInput {
                layer: lyr,
                claimed_level: 5,
                evidences: vec![],
            })
            .collect(),
    };
    let rep2 = evaluate_maturity(&empty_claims);
    assert_eq!(rep2.effective_level, 1);
    assert_eq!(rep2.evidence_debt_warnings.len(), 5);
}

#[test]
fn test_high_impact_internal_only_role() {
    let res = evaluate_high_impact(&HighImpactInput {
        customer_facing: false,
        developed_in_house_or_commissioned: true,
        ..Default::default()
    });
    assert_eq!(res.provider_role, ProviderRole::InternalOnly);
    assert!(!res.is_high_impact);
}

#[test]
fn test_exporters_markdown_html_json_xlsx() {
    let res = assess_risk(&preset_bank_credit_scoring(), None);
    let (uc_id, cells) = preset_matrix_conditional_launch();
    let mat = analyze_matrix_gaps(&uc_id, &cells);
    let bom = analyze_supply_chain(&preset_supply_chain_drill());
    let maturity = evaluate_maturity(&preset_maturity_sample());

    let md = render_assessment_markdown(&res, Some(&mat), Some(&maturity));
    assert!(md.contains("# K-FAIR 금융 AI 위험평가 보고서"));

    let html = render_assessment_html(&res, Some(&mat), Some(&maturity));
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("SHA-256 Integrity Digest"));

    let xlsx_bytes =
        build_excel_workbook_bytes(&res, Some(&mat), Some(&bom), Some(&maturity)).unwrap();
    assert_eq!(&xlsx_bytes[..4], b"PK\x03\x04");

    let dir = tempdir().unwrap();
    for (fmt, ext) in [("json", "json"), ("md", "md"), ("html", "html"), ("xlsx", "xlsx")] {
        let path = dir.path().join(format!("report.{ext}"));
        export_report_file(&path, fmt, &res, Some(&mat), Some(&bom), Some(&maturity)).unwrap();
        let meta = fs::metadata(&path).unwrap();
        assert!(meta.len() > 100, "format {fmt} produced too small output");
    }
}

#[test]
fn test_cli_binary_all_subcommands_and_yaml_input() {
    let bin = env!("CARGO_BIN_EXE_kfair");

    let run = |args: &[&str]| {
        let out = Command::new(bin).args(args).output().unwrap();
        assert!(
            out.status.success(),
            "kfair {:?} failed:\nstdout: {}\nstderr: {}",
            args,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        out
    };

    run(&["assess", "--preset", "bank_credit"]);
    let json_assess = run(&["assess", "--preset", "bank_credit", "--json-out"]);
    let parsed: serde_json::Value = serde_json::from_slice(&json_assess.stdout).unwrap();
    assert!(matches!(
        parsed["final_tier"].as_str(),
        Some("HIGH") | Some("CRITICAL")
    ));

    run(&["assess", "--all-presets", "--json-out"]);

    let sample_yaml = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("examples")
        .join("sample_service.yaml");
    assert!(sample_yaml.exists(), "sample_service.yaml must exist");
    let yaml_out = run(&["assess", "--input", sample_yaml.to_str().unwrap(), "--json-out"]);
    let yaml_parsed: serde_json::Value = serde_json::from_slice(&yaml_out.stdout).unwrap();
    assert_eq!(yaml_parsed["service"]["usecase_id"], "AI-BNK-DEMO-01");

    run(&["calibrate"]);
    run(&["calibrate", "--json-out"]);
    run(&["matrix"]);
    run(&["temple", "--json-out"]);
    run(&["crosswalk", "-q", "FSB"]);
    run(&["sector"]);
    run(&["sector", "banking"]);
    run(&["bom"]);
    run(&["audit", "--ai-type", "agentic", "--tier", "HIGH", "--population", "25000"]);
    run(&["maturity"]);

    let dir = tempdir().unwrap();
    for (fmt, ext) in [("json", "json"), ("md", "md"), ("html", "html"), ("xlsx", "xlsx")] {
        let out_file = dir.path().join(format!("cli_report.{ext}"));
        run(&[
            "export",
            "--preset",
            "insurance_genai",
            "--format",
            fmt,
            "-o",
            out_file.to_str().unwrap(),
        ]);
        assert!(out_file.exists());
        assert!(fs::metadata(&out_file).unwrap().len() > 100);
    }
}

#[test]
fn test_risk_item_numeric_bounds_rejected_on_deserialize_and_validate() {
    // Regression: mitigation_rate: 50 (a percentage, not a ratio) used to
    // deserialize and score a negative residual, potentially classifying a
    // high-risk service as LOW. Python RiskItemAssessment bounds must hold.
    let template = |max_weight: &str, exposure: &str, mitigation: &str| {
        format!(
            r#"{{
                "service": {{"usecase_id": "AI-BOUNDS", "name": "Bounds", "sector": "banking", "ai_type": "predictive"}},
                "items": [{{
                    "item_id": "LEG-1", "principle": "legality",
                    "name_ko": "항목", "name_en": "Item",
                    "max_weight": {max_weight},
                    "exposure_ratio": {exposure},
                    "mitigation_rate": {mitigation}
                }}]
            }}"#
        )
    };
    for (w, e, m, field) in [
        ("8", "0.7", "50", "mitigation_rate"),
        ("8", "0.7", "-0.1", "mitigation_rate"),
        ("8", "1.5", "0.5", "exposure_ratio"),
        ("8", "-0.1", "0.5", "exposure_ratio"),
        ("101", "0.7", "0.5", "max_weight"),
        ("-1", "0.7", "0.5", "max_weight"),
    ] {
        let err = serde_json::from_str::<RiskAssessmentInput>(&template(w, e, m))
            .expect_err(&format!("{field} out of range must be rejected"));
        assert!(
            err.to_string().contains(field),
            "error should name {field}: {err}"
        );
    }
    // Boundary values are valid.
    let ok: RiskAssessmentInput =
        serde_json::from_str(&template("100", "1.0", "1.0")).unwrap();
    assert!(ok.validate().is_ok());
    let ok_zero: RiskAssessmentInput =
        serde_json::from_str(&template("0", "0.0", "0.0")).unwrap();
    assert!(ok_zero.validate().is_ok());

    // Non-finite values (not representable in JSON) are rejected by validate().
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut inp = preset_bank_credit_scoring();
        inp.items[0].mitigation_rate = bad;
        assert!(inp.validate().is_err(), "mitigation_rate={bad} must fail");
        let mut inp = preset_bank_credit_scoring();
        inp.items[0].max_weight = bad;
        assert!(inp.validate().is_err(), "max_weight={bad} must fail");
    }
}

#[test]
fn test_html_export_includes_warnings_and_supporting_reports() {
    // Regression: HTML used to omit reassessment triggers, judgment audit
    // flags, and supplied matrix/maturity reports (they only fed the digest).
    let mut inp = preset_bank_credit_scoring();
    inp.items[0].judgment_note = "HTML-AUDIT-FLAG-MARKER".into();
    inp.reassessment_triggers = ReassessmentTriggersInput {
        last_assessed_date: NaiveDate::from_ymd_opt(2025, 1, 1),
        expiry_months: 12,
        ..Default::default()
    };
    let res = assess_risk(&inp, NaiveDate::from_ymd_opt(2026, 6, 1));
    assert!(!res.active_reassessment_triggers.is_empty());
    assert!(res
        .judgment_audit_flags
        .iter()
        .any(|f| f.contains("HTML-AUDIT-FLAG-MARKER")));

    let (uc_id, cells) = preset_matrix_conditional_launch();
    let mat = analyze_matrix_gaps(&uc_id, &cells);
    let maturity = evaluate_maturity(&preset_maturity_sample());
    let html = render_assessment_html(&res, Some(&mat), Some(&maturity));

    assert!(html.contains("재평가 트리거 경보"), "reassessment section");
    assert!(html.contains(&res.active_reassessment_triggers[0]));
    assert!(html.contains("HTML-AUDIT-FLAG-MARKER"), "audit flag body");
    assert!(html.contains("매트릭스 공백 분석"), "matrix section");
    assert!(html.contains(&mat.usecase_id));
    assert!(html.contains(&format!("{:.1}%", mat.readiness_pct)));
    if let Some(blocker) = mat.pre_launch_blockers.first() {
        assert!(html.contains(&blocker.coord), "pre-launch blocker coord");
    }
    assert!(html.contains("조직 성숙도"), "maturity section");
    assert!(html.contains(&maturity.organization_name));
    assert!(html.contains(&maturity.board_3slide_pack[0].title));

    // Without supporting reports, no demo sections appear.
    let bare = render_assessment_html(&res, None, None);
    assert!(!bare.contains("매트릭스 공백 분석"));
    assert!(!bare.contains(&maturity.organization_name));
    assert!(bare.contains("HTML-AUDIT-FLAG-MARKER"));
}

#[test]
fn test_cli_file_based_export_excludes_demo_supporting_reports() {
    // Regression: exporting a user-supplied assessment file used to attach
    // the insurance demo matrix (AI-INS-004), sample supply-chain drill, and
    // sample maturity diagnosis as if they were the service's own results.
    let bin = env!("CARGO_BIN_EXE_kfair");
    let sample_yaml = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("examples")
        .join("sample_service.yaml");
    let dir = tempdir().unwrap();
    for (fmt, ext) in [("json", "json"), ("md", "md"), ("html", "html")] {
        let out_file = dir.path().join(format!("file_report.{ext}"));
        let out = Command::new(bin)
            .args([
                "export",
                "--input",
                sample_yaml.to_str().unwrap(),
                "--format",
                fmt,
                "-o",
                out_file.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "export {fmt} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = fs::read_to_string(&out_file).unwrap();
        assert!(text.contains("AI-BNK-DEMO-01"), "{fmt} keeps the service");
        assert!(!text.contains("AI-INS-004"), "{fmt} must not attach demo matrix");
        assert!(
            !text.contains("K-Finance Holding Group"),
            "{fmt} must not attach demo maturity"
        );
        assert!(
            !text.contains("매트릭스 공백 분석"),
            "{fmt} must not contain a matrix section"
        );
        if fmt == "json" {
            let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert!(parsed["matrix"].is_null());
            assert!(parsed["supply_chain"].is_null());
            assert!(parsed["maturity"].is_null());
        }
    }
}
