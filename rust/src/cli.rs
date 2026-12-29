//! High-performance clap CLI interface for K-FAIR Financial AI Risk Management Toolkit.

use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};

use crate::engines::audit::build_audit_plan;
use crate::engines::bom::analyze_supply_chain;
use crate::engines::crosswalk::query_crosswalk;
use crate::engines::matrix::{analyze_matrix_gaps, get_temple_structure};
use crate::engines::maturity::evaluate_maturity;
use crate::engines::scoring::{assess_risk, assess_risk_batch, calibrate_assessments};
use crate::engines::sectors::{get_all_sectors, get_sector_profile};
use crate::exporters::export_report_file;
use crate::models::{AIType, FinancialSector, RiskAssessmentInput, RiskTier};
use crate::presets::{
    all_preset_assessments, get_preset_assessment, preset_calibration_pair,
    preset_matrix_conditional_launch, preset_maturity_sample, preset_supply_chain_drill,
    PRESET_NAMES,
};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum PresetArg {
    #[value(name = "bank_credit")]
    BankCredit,
    #[value(name = "insurance_genai")]
    InsuranceGenai,
    #[value(name = "trading_agent")]
    TradingAgent,
}

impl PresetArg {
    pub fn as_str(&self) -> &'static str {
        match self {
            PresetArg::BankCredit => "bank_credit",
            PresetArg::InsuranceGenai => "insurance_genai",
            PresetArg::TradingAgent => "trading_agent",
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ExportFormat {
    Md,
    Json,
    Xlsx,
    Html,
}

impl ExportFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExportFormat::Md => "md",
            ExportFormat::Json => "json",
            ExportFormat::Xlsx => "xlsx",
            ExportFormat::Html => "html",
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "kfair",
    version,
    about = "K-FAIR: Open-Source Financial AI Risk Management, Governance & Audit CLI (Rust)"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Run K-FAIR quantitative risk scoring (100-pt), High-Impact AI check & 25/50/75 tiering.
    Assess {
        /// Built-in sample service preset.
        #[arg(long, value_enum, default_value_t = PresetArg::BankCredit)]
        preset: PresetArg,
        /// JSON/YAML assessment input file.
        #[arg(long, value_name = "FILE")]
        input: Option<PathBuf>,
        /// Evaluate all built-in presets in parallel (Rayon).
        #[arg(long)]
        all_presets: bool,
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Compare 1st-line (business) vs 2nd-line (risk org) evaluations & decompose scoring gaps.
    Calibrate {
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Analyze the K-FAIR 5x6 (30-cell) matrix gaps & draft conditional approval.
    Matrix {
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Display the K-FAIR 'AI Risk Temple' 5-layer architectural specification.
    Temple {
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Bidirectional crosswalk translator across FSC 7 Principles, NIST, ISO, OECD, EU, FSB, SR 26-2.
    Crosswalk {
        /// Search term (e.g., 'MEASURE 2', '42001', 'FSB', '금융안정').
        #[arg(short, long, default_value = "")]
        query: String,
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Inspect risk profile, laws & controls for any of the 12 financial sectors.
    Sector {
        /// Optional sector code (e.g., 'banking', 'securities', 'fmi'). Omit to list all 12.
        sector_name: Option<String>,
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Reconcile 3rd-party registry, AI/ML-BOM & operational baseline; detect SPOFs & L5 KRIs.
    Bom {
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Generate Chapter 13 AI-type control test plan & 4-mode hybrid sampling design.
    Audit {
        /// AI modality / operational paradigm.
        #[arg(long, value_enum, default_value_t = AIType::Generative)]
        ai_type: AIType,
        /// Risk tier.
        #[arg(long, value_enum, default_value_t = RiskTier::High)]
        tier: RiskTier,
        /// Population size for sampling design.
        #[arg(long, default_value_t = 10000)]
        population: usize,
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Evaluate L1-L5 weakest-link maturity, 18-month roadmap & Board 3-slide briefing pack.
    Maturity {
        /// Print raw JSON output.
        #[arg(long)]
        json_out: bool,
    },

    /// Export full K-FAIR assessment workbook to Excel (.xlsx), Markdown (.md), HTML (.html), or JSON.
    Export {
        /// Built-in sample service preset.
        #[arg(long, value_enum, default_value_t = PresetArg::BankCredit)]
        preset: PresetArg,
        /// Optional JSON/YAML assessment input file (overrides --preset).
        #[arg(long, value_name = "FILE")]
        input: Option<PathBuf>,
        /// Output format.
        #[arg(long = "format", value_enum, default_value_t = ExportFormat::Xlsx)]
        fmt: ExportFormat,
        /// Output file path.
        #[arg(short, long, value_name = "PATH")]
        output: PathBuf,
    },
}

pub fn load_assessment_input(
    preset: PresetArg,
    input_file: Option<&Path>,
) -> Result<RiskAssessmentInput> {
    if let Some(path) = input_file {
        let raw_text = fs::read_to_string(path)
            .with_context(|| format!("Failed to read input file: {}", path.display()))?;
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let parsed = if ext == "yml" || ext == "yaml" {
            serde_yaml::from_str::<RiskAssessmentInput>(&raw_text)
                .with_context(|| format!("Failed to parse YAML file: {}", path.display()))?
        } else {
            serde_json::from_str::<RiskAssessmentInput>(&raw_text)
                .with_context(|| format!("Failed to parse JSON file: {}", path.display()))?
        };
        parsed
            .validate()
            .map_err(|e| anyhow::anyhow!("Invalid assessment input: {e}"))?;
        return Ok(parsed);
    }

    let preset_input = get_preset_assessment(preset.as_str()).ok_or_else(|| {
        anyhow::anyhow!(
            "Unknown preset '{}'. Choose from: {}",
            preset.as_str(),
            PRESET_NAMES.join(", ")
        )
    })?;
    preset_input
        .validate()
        .map_err(|e| anyhow::anyhow!("Invalid assessment input: {e}"))?;
    Ok(preset_input)
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    execute(cli)
}

pub fn execute(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Assess {
            preset,
            input,
            all_presets,
            json_out,
        } => {
            if all_presets {
                let inputs = all_preset_assessments();
                let results = assess_risk_batch(&inputs, None);
                if json_out {
                    println!("{}", serde_json::to_string_pretty(&results)?);
                } else {
                    println!("=== K-FAIR Parallel Batch Risk Assessment ({} presets) ===", results.len());
                    for r in &results {
                        println!(
                            "  [{}] {} | inherent={:.2} residual={:.2} | {} -> {} | HighImpact={}",
                            r.service.usecase_id,
                            r.service.name,
                            r.inherent_total,
                            r.residual_total,
                            r.base_tier,
                            r.final_tier,
                            r.high_impact_result.is_high_impact
                        );
                    }
                }
                return Ok(());
            }

            let inp = load_assessment_input(preset, input.as_deref())?;
            let res = assess_risk(&inp, None);
            if json_out {
                println!("{}", serde_json::to_string_pretty(&res)?);
                return Ok(());
            }

            println!("============================================================");
            println!("K-FAIR L3 위험평가 결과");
            println!("============================================================");
            println!("서비스: {} (`{}`)", res.service.name, res.service.usecase_id);
            println!("업권: {} | AI 유형: {}", res.service.sector, res.service.ai_type);
            println!(
                "내재위험: {:.2} → 잔여위험: {:.2} / 100.0",
                res.inherent_total, res.residual_total
            );
            println!("정량 등급: {} → 최종 확정 등급: {}", res.base_tier, res.final_tier);
            println!(
                "인공지능기본법: 지위={} | 고영향 AI={}",
                res.high_impact_result.provider_role, res.high_impact_result.is_high_impact
            );
            println!("권장 인적 개입: {}", res.recommended_human_oversight);
            println!();
            println!("4대 정량 원칙별 배점 및 잔여위험:");
            println!(
                "  {:<14} {:>8} {:>10} {:>10} {:>10}",
                "원칙", "배점", "내재위험", "잔여위험", "경감률"
            );
            for (k, v) in &res.principle_breakdown {
                println!(
                    "  {:<14} {:>8.1} {:>10.2} {:>10.2} {:>9.1}%",
                    k, v.max_weight, v.inherent, v.residual, v.mitigation_pct
                );
            }

            if !res.tier_overrides_applied.is_empty() {
                println!("\n등급 상향·거부권 규칙 작동:");
                for ov in &res.tier_overrides_applied {
                    println!("  • {}", ov);
                }
            }

            println!("\n필수 적용 통제:");
            for ctrl in &res.required_controls {
                println!("  ✓ {}", ctrl);
            }
        }

        Commands::Calibrate { json_out } => {
            let (uc_id, first_line, second_line) = preset_calibration_pair();
            let report = calibrate_assessments(&uc_id, &first_line, &second_line);
            if json_out {
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }

            println!("============================================================");
            println!("K-FAIR 1선 vs 2선 캘리브레이션 격차 분해");
            println!("============================================================");
            println!("유스케이스: {}", report.usecase_id);
            println!(
                "1선(사업부) 잔여위험: {:.2} ({})",
                report.first_line_total, report.first_line_tier
            );
            println!(
                "2선(전담조직) 잔여위험: {:.2} ({})",
                report.second_line_total, report.second_line_tier
            );
            println!(
                "총 격차: {:+.2}점 (문항 해석 격차: {:+.2} | 경감 이행률 인정 격차: {:+.2})",
                report.total_score_gap, report.interpretation_gap_sum, report.mitigation_gap_sum
            );
            println!("\n항목별 격차 분해 (|gap| >= 0.5):");
            for item in &report.item_comparisons {
                if item.total_gap.abs() >= 0.5 {
                    println!(
                        "  {} | {} | 1선={:.2} 2선={:.2} | 해석={:+.2} 이행률={:+.2} | {}",
                        item.item_id,
                        item.name_ko,
                        item.first_line_residual,
                        item.second_line_residual,
                        item.interpretation_gap,
                        item.mitigation_recognition_gap,
                        item.dominant_cause
                    );
                }
            }
        }

        Commands::Matrix { json_out } => {
            let (uc_id, cells) = preset_matrix_conditional_launch();
            let report = analyze_matrix_gaps(&uc_id, &cells);
            if json_out {
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }

            println!("============================================================");
            println!("K-FAIR 5×6 매트릭스 공백 분석");
            println!("============================================================");
            println!("유스케이스: {}", report.usecase_id);
            println!(
                "전체 준비도: {:.1}% (완료 {} / 부분 {} / 공백 {})",
                report.readiness_pct, report.ready_cells, report.partial_cells, report.missing_cells
            );
            println!(
                "출시 전 필수 보완: {}건 | 출시 후 60일 보완: {}건",
                report.pre_launch_blockers.len(),
                report.post_launch_60d_items.len()
            );
            println!("권고: {}", report.recommendation);
            for clause in &report.committee_resolution_draft {
                println!("  • {}", clause);
            }
        }

        Commands::Temple { json_out } => {
            let temple = get_temple_structure();
            if json_out {
                println!("{}", serde_json::to_string_pretty(&temple)?);
                return Ok(());
            }
            println!("=== K-FAIR AI Risk Temple ===");
            println!("Capstone: {}", temple.capstone);
            println!("Build Order: {}", temple.build_order);
            println!("Audit Order: {}", temple.audit_order);
            for l in &temple.layers {
                println!("  [{}] {} — {} ({})", l.layer, l.name_ko, l.temple_part, l.question);
            }
        }

        Commands::Crosswalk { query, json_out } => {
            let rows = query_crosswalk(&query);
            if json_out {
                println!("{}", serde_json::to_string_pretty(&rows)?);
                return Ok(());
            }

            let label = if query.is_empty() { "전체" } else { &query };
            println!(
                "=== K-FAIR 글로벌 표준 크로스워크 (검색어: '{}', {}건) ===",
                label,
                rows.len()
            );
            for r in &rows {
                println!(
                    "- [{}] {} ({})",
                    r.id,
                    r.fsc_principle_ko,
                    r.kfair_layers.join(", ")
                );
                println!("    NIST: {}", r.nist_ai_rmf);
                println!("    ISO : {}", r.iso_standards);
                println!("    FSB : {}", r.fsb_bis_imf);
            }
        }

        Commands::Sector {
            sector_name,
            json_out,
        } => {
            if let Some(name) = sector_name {
                let sec = FinancialSector::from_str(&name).map_err(|e| anyhow::anyhow!(e))?;
                let prof = get_sector_profile(sec);
                if json_out {
                    println!("{}", serde_json::to_string_pretty(&prof)?);
                    return Ok(());
                }
                println!("=== 업권 프로파일: {} ===", prof.name_ko);
                println!("핵심 법령: {}", prof.key_laws.join(", "));
                println!("\n주요 위험 요인:");
                for r in &prof.top_risks {
                    println!("  • {}", r);
                }
                println!("\n핵심 통제 방안:");
                for c in &prof.key_controls {
                    println!("  ✓ {}", c);
                }
            } else {
                let all = get_all_sectors();
                if json_out {
                    println!("{}", serde_json::to_string_pretty(&all)?);
                    return Ok(());
                }
                println!("=== K-FAIR 12개 금융 업권 목록 ===");
                for s in &all {
                    println!(
                        "  {:<22} | {} | 중점: {}",
                        s.sector,
                        s.name_ko,
                        s.priority_layers.join(", ")
                    );
                }
            }
        }

        Commands::Bom { json_out } => {
            let report = analyze_supply_chain(&preset_supply_chain_drill());
            if json_out {
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }

            println!("=== L5 공급망 KRI ===");
            println!(
                "  subprocessor_unknown_rate_pct     : {:.1}%",
                report.kris.subprocessor_unknown_rate_pct
            );
            println!(
                "  max_common_cause_concentration_pct: {:.1}%",
                report.kris.max_common_cause_concentration_pct
            );
            println!(
                "  mutable_alias_rate_pct            : {:.1}%",
                report.kris.mutable_alias_rate_pct
            );
            println!(
                "  unverified_backup_rate_pct        : {:.1}%",
                report.kris.unverified_backup_rate_pct
            );
            println!(
                "  avg_log_completeness_pct          : {:.1}%",
                report.kris.avg_log_completeness_pct
            );
            println!(
                "  reconciliation_gap_count          : {}",
                report.kris.reconciliation_gap_count
            );

            println!("\n3장부(계약·BOM·운영기준선) 대사 발견사항:");
            for f in &report.reconciliation_findings {
                println!(
                    "  [{}] {}/{} — {} : {}",
                    f.severity, f.usecase_id, f.component_id, f.category, f.detail
                );
            }
        }

        Commands::Audit {
            ai_type,
            tier,
            population,
            json_out,
        } => {
            if population == 0 {
                bail!("--population must be greater than 0");
            }
            let plan = build_audit_plan(ai_type, tier, population, 0.05, 0.95);
            if json_out {
                println!("{}", serde_json::to_string_pretty(&plan)?);
                return Ok(());
            }

            let samp = &plan.hybrid_sampling_design;
            println!("============================================================");
            println!("K-FAIR 운영보증 · 감사 표본 설계");
            println!("============================================================");
            println!("AI 유형: {} | 위험등급: {}", plan.name_ko, plan.risk_tier);
            println!("모집단 단위: {} (규모: {}건)", plan.population_unit, population);
            println!(
                "권장 표본 총계: {}건 (무작위 {} / 위험층화 {} / 예외판단 {} / 적대적시험 {})",
                samp.total_planned_cases,
                samp.random_sample.count,
                samp.risk_stratified_sample.count,
                samp.exception_judgment_sample.count,
                samp.adversarial_test_cases.count
            );
            println!("{}", samp.irreversible_guidance);
        }

        Commands::Maturity { json_out } => {
            let report = evaluate_maturity(&preset_maturity_sample());
            if json_out {
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }

            println!("============================================================");
            println!("K-FAIR 조직 성숙도 진단 (Ch. 28)");
            println!("============================================================");
            println!("조직: {}", report.organization_name);
            println!("실효 성숙도 (최저 계층 기준): {}", report.effective_level_name);
            println!(
                "최약 계층: {} | 증거 부채 경고: {}건",
                report.weakest_layers.join(", "),
                report.evidence_debt_warnings.len()
            );
            for w in &report.evidence_debt_warnings {
                println!("  ⚠ {}", w);
            }
            for slide in &report.board_3slide_pack {
                println!("\nSlide {}: {}", slide.slide, slide.title);
                println!("  {}", slide.key_message);
            }
        }

        Commands::Export {
            preset,
            input,
            fmt,
            output,
        } => {
            // A user-supplied assessment file has no matching matrix,
            // supply-chain, or maturity inputs, so export it without the
            // built-in demo supporting reports: attaching the insurance
            // matrix / sample drill / sample maturity diagnosis would put
            // fabricated governance conclusions in a real service's report.
            // Demo presets keep the full demo bundle.
            let file_based = input.is_some();
            let inp = load_assessment_input(preset, input.as_deref())?;
            let res = assess_risk(&inp, None);
            let (mat, bom_rep, mat_rep) = if file_based {
                (None, None, None)
            } else {
                let (uc_id, cells) = preset_matrix_conditional_launch();
                (
                    Some(analyze_matrix_gaps(&uc_id, &cells)),
                    Some(analyze_supply_chain(&preset_supply_chain_drill())),
                    Some(evaluate_maturity(&preset_maturity_sample())),
                )
            };
            let saved = export_report_file(
                &output,
                fmt.as_str(),
                &res,
                mat.as_ref(),
                bom_rep.as_ref(),
                mat_rep.as_ref(),
            )?;
            println!(
                "✓ Exported K-FAIR report ({}) to: {}",
                fmt.as_str(),
                saved.display()
            );
        }
    }

    Ok(())
}
