//! Exporters for K-FAIR reports: Markdown, JSON, HTML, and multi-sheet Excel (.xlsx).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::engines::crosswalk::get_crosswalk;
use crate::models::{
    MatrixGapReport, MaturityReport, RiskAssessmentResult, SupplyChainRiskReport,
};

/// Compute lowercase hex SHA-256 digest of bytes for evidence/report integrity.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(&mut out, "{:02x}", b);
    }
    out
}

/// Render a structured K-FAIR Markdown report suitable for committee packets or Git.
pub fn render_assessment_markdown(
    result: &RiskAssessmentResult,
    matrix_report: Option<&MatrixGapReport>,
    maturity_report: Option<&MaturityReport>,
) -> String {
    let mut lines: Vec<String> = vec![
        format!(
            "# K-FAIR 금융 AI 위험평가 보고서 — {} (`{}`)",
            result.service.name, result.service.usecase_id
        ),
        String::new(),
        "## 1. 종합 판정 요약 (Executive Summary)".into(),
        format!(
            "- **업권 / AI 유형**: `{}` / `{}`",
            result.service.sector, result.service.ai_type
        ),
        format!("- **담당 부서**: {}", result.service.owner_department),
        format!("- **내재위험 합계**: `{:.2}` / 100.00", result.inherent_total),
        format!("- **경감 효과**: `-{:.2}`", result.mitigation_reduction),
        format!(
            "- **잔여위험 총점**: **`{:.2}`** / 100.00",
            result.residual_total
        ),
        format!(
            "- **정량 기준 등급**: `{}` → **최종 확정 등급**: **`{}`**",
            result.base_tier, result.final_tier
        ),
        format!(
            "- **권장 인적 개입 수준**: {}",
            result.recommended_human_oversight
        ),
        format!(
            "- **인공지능기본법 사업자 지위**: `{}` | **고영향 AI 해당**: `{}`",
            result.high_impact_result.provider_role, result.high_impact_result.is_high_impact
        ),
        String::new(),
    ];

    if !result.tier_overrides_applied.is_empty() {
        lines.push("### 등급 상향·거부권 규칙 작동 내역".into());
        for ov in &result.tier_overrides_applied {
            lines.push(format!("- {}", ov));
        }
        lines.push(String::new());
    }

    lines.push("## 2. 4대 정량 원칙별 배점 및 잔여위험".into());
    lines.push("| 원칙 | 배점 | 내재위험 | 잔여위험 | 경감률(%) |".into());
    lines.push("|---|---:|---:|---:|---:|".into());
    for (p_key, vals) in &result.principle_breakdown {
        lines.push(format!(
            "| {} | {:.1} | {:.2} | {:.2} | {:.1}% |",
            p_key, vals.max_weight, vals.inherent, vals.residual, vals.mitigation_pct
        ));
    }
    lines.push(String::new());

    lines.push("## 3. 16개 세부 항목별 평가 결과".into());
    lines.push("| ID | 항목명 | 배점 | 노출비율 | 내재위험 | 경감률 | 잔여위험 | 증적 참조 |".into());
    lines.push("|---|---|---:|---:|---:|---:|---:|---|".into());
    for item in &result.item_results {
        let ev = if item.evidence_ref.is_empty() {
            "-"
        } else {
            &item.evidence_ref
        };
        lines.push(format!(
            "| {} | {} | {:.1} | {:.0}% | {:.2} | {:.0}% | **{:.2}** | {} |",
            item.item_id,
            item.name_ko,
            item.max_weight,
            item.exposure_ratio * 100.0,
            item.inherent_score,
            item.mitigation_rate * 100.0,
            item.residual_score,
            ev
        ));
    }
    lines.push(String::new());

    lines.push("## 4. 등급별 필수 통제 요구사항".into());
    for ctrl in &result.required_controls {
        lines.push(format!("- {}", ctrl));
    }
    lines.push(String::new());

    if !result.active_stability_triggers.is_empty() {
        lines.push("## 5. L5 금융안정 정성 트리거 작동 현황".into());
        for st in &result.active_stability_triggers {
            lines.push(format!("- **{}**: {}", st.name, st.action));
        }
        lines.push(String::new());
    }

    if !result.active_reassessment_triggers.is_empty() {
        lines.push("## 6. 재평가 트리거 경보".into());
        for rt in &result.active_reassessment_triggers {
            lines.push(format!("- {}", rt));
        }
        lines.push(String::new());
    }

    if !result.judgment_audit_flags.is_empty() {
        lines.push("## 7. 판단 개입 및 검증 유의사항 (Self-Declared Audit Flags)".into());
        for flag in &result.judgment_audit_flags {
            lines.push(format!("- {}", flag));
        }
        lines.push(String::new());
    }

    if let Some(m) = matrix_report {
        lines.push("## 8. K-FAIR 5×6 매트릭스 공백 분석".into());
        lines.push(format!(
            "- **준비도**: `{:.1}%` (완료 {} / 부분 {} / 공백 {})",
            m.readiness_pct, m.ready_cells, m.partial_cells, m.missing_cells
        ));
        lines.push(format!("- **심의 권고**: {}", m.recommendation));
        lines.push(String::new());
        lines.push("### 위원회 의결 주문 초안".into());
        for clause in &m.committee_resolution_draft {
            lines.push(format!("- {}", clause));
        }
        lines.push(String::new());
    }

    if let Some(mat) = maturity_report {
        lines.push(format!(
            "## 9. 조직 성숙도 및 이사회 3장 요약 ({})",
            mat.organization_name
        ));
        lines.push(format!(
            "- **실효 성숙도 (최저 계층 기준)**: **{}** (최약 계층: {})",
            mat.effective_level_name,
            mat.weakest_layers.join(", ")
        ));
        lines.push(String::new());
        for slide in &mat.board_3slide_pack {
            lines.push(format!("### Slide {}: {}", slide.slide, slide.title));
            lines.push(format!("> {}", slide.key_message));
            for b in &slide.bullets {
                lines.push(format!("- {}", b));
            }
            lines.push(String::new());
        }
    }

    lines.join("\n")
}

/// Render a self-contained HTML report for executive/committee review.
pub fn render_assessment_html(
    result: &RiskAssessmentResult,
    matrix_report: Option<&MatrixGapReport>,
    maturity_report: Option<&MaturityReport>,
) -> String {
    let md = render_assessment_markdown(result, matrix_report, maturity_report);
    let digest = sha256_hex(md.as_bytes());
    let mut rows = String::new();
    for item in &result.item_results {
        let ev = if item.evidence_ref.is_empty() {
            "-"
        } else {
            &item.evidence_ref
        };
        let _ = writeln!(
            &mut rows,
            "<tr><td>{}</td><td>{}</td><td>{:.1}</td><td>{:.0}%</td><td>{:.2}</td><td>{:.0}%</td><td><strong>{:.2}</strong></td><td>{}</td></tr>",
            escape_html(&item.item_id),
            escape_html(&item.name_ko),
            item.max_weight,
            item.exposure_ratio * 100.0,
            item.inherent_score,
            item.mitigation_rate * 100.0,
            item.residual_score,
            escape_html(ev),
        );
    }

    let mut controls_html = String::new();
    for ctrl in &result.required_controls {
        let _ = writeln!(&mut controls_html, "<li>{}</li>", escape_html(ctrl));
    }

    // Warnings and supplied supporting reports must be visible in the HTML
    // body itself, not only folded into the Markdown digest below the fold:
    // committee reviewers choosing HTML need the same reassessment/audit
    // warnings and matrix/maturity findings as the Markdown export.
    let mut warnings_html = String::new();
    let mut push_list_section = |title: &str, items: &[String]| {
        if items.is_empty() {
            return;
        }
        let _ = writeln!(&mut warnings_html, "<h2>{}</h2>", escape_html(title));
        warnings_html.push_str("<ul>\n");
        for item in items {
            let _ = writeln!(&mut warnings_html, "<li>{}</li>", escape_html(item));
        }
        warnings_html.push_str("</ul>\n");
    };
    push_list_section(
        "등급 상향·거부권 규칙 작동 내역",
        &result.tier_overrides_applied,
    );
    let stability: Vec<String> = result
        .active_stability_triggers
        .iter()
        .map(|st| format!("{}: {}", st.name, st.action))
        .collect();
    push_list_section("L5 금융안정 정성 트리거 작동 현황", &stability);
    push_list_section("재평가 트리거 경보", &result.active_reassessment_triggers);
    push_list_section(
        "판단 개입 및 검증 유의사항 (Self-Declared Audit Flags)",
        &result.judgment_audit_flags,
    );

    let mut matrix_html = String::new();
    if let Some(m) = matrix_report {
        let _ = writeln!(
            &mut matrix_html,
            "<h2>K-FAIR 5×6 매트릭스 공백 분석 ({})</h2>",
            escape_html(&m.usecase_id)
        );
        let _ = writeln!(
            &mut matrix_html,
            "<p>준비도: <strong>{:.1}%</strong> (완료 {} / 부분 {} / 공백 {})</p>",
            m.readiness_pct, m.ready_cells, m.partial_cells, m.missing_cells
        );
        let _ = writeln!(
            &mut matrix_html,
            "<p>심의 권고: {}</p>",
            escape_html(&m.recommendation)
        );
        if !m.pre_launch_blockers.is_empty() {
            matrix_html.push_str("<h3>출시 전 차단 항목 (Pre-launch Blockers)</h3>\n<ul>\n");
            for b in &m.pre_launch_blockers {
                let _ = writeln!(
                    &mut matrix_html,
                    "<li>[{}] {} — {} (담당: {}, 기대 증적: {})</li>",
                    escape_html(&b.coord),
                    escape_html(&b.activity),
                    escape_html(&b.status),
                    escape_html(&b.recommended_owner),
                    escape_html(&b.expected_evidence),
                );
            }
            matrix_html.push_str("</ul>\n");
        }
        if !m.committee_resolution_draft.is_empty() {
            matrix_html.push_str("<h3>위원회 의결 주문 초안</h3>\n<ul>\n");
            for clause in &m.committee_resolution_draft {
                let _ = writeln!(&mut matrix_html, "<li>{}</li>", escape_html(clause));
            }
            matrix_html.push_str("</ul>\n");
        }
    }

    let mut maturity_html = String::new();
    if let Some(mat) = maturity_report {
        let _ = writeln!(
            &mut maturity_html,
            "<h2>조직 성숙도 및 이사회 3장 요약 ({})</h2>",
            escape_html(&mat.organization_name)
        );
        let _ = writeln!(
            &mut maturity_html,
            "<p>실효 성숙도 (최저 계층 기준): <strong>{}</strong> (최약 계층: {})</p>",
            escape_html(&mat.effective_level_name),
            escape_html(&mat.weakest_layers.join(", "))
        );
        if !mat.evidence_debt_warnings.is_empty() {
            maturity_html.push_str("<h3>증거 부채 경고</h3>\n<ul>\n");
            for w in &mat.evidence_debt_warnings {
                let _ = writeln!(&mut maturity_html, "<li>{}</li>", escape_html(w));
            }
            maturity_html.push_str("</ul>\n");
        }
        for slide in &mat.board_3slide_pack {
            let _ = writeln!(
                &mut maturity_html,
                "<h3>Slide {}: {}</h3>",
                slide.slide,
                escape_html(&slide.title)
            );
            let _ = writeln!(
                &mut maturity_html,
                "<p>{}</p>",
                escape_html(&slide.key_message)
            );
            if !slide.bullets.is_empty() {
                maturity_html.push_str("<ul>\n");
                for b in &slide.bullets {
                    let _ = writeln!(&mut maturity_html, "<li>{}</li>", escape_html(b));
                }
                maturity_html.push_str("</ul>\n");
            }
        }
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="ko">
<head>
<meta charset="utf-8">
<title>K-FAIR Risk Assessment Report — {name}</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; max-width: 1080px; margin: 2rem auto; padding: 0 1rem; color: #0f172a; line-height: 1.5; }}
  h1, h2 {{ color: #1e293b; border-bottom: 1px solid #e2e8f0; padding-bottom: 0.4rem; }}
  .summary {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem; margin: 1rem 0; }}
  .card {{ background: #f8fafc; border: 1px solid #cbd5e1; border-radius: 8px; padding: 0.9rem; }}
  .tier {{ font-weight: 700; color: #991b1b; }}
  table {{ width: 100%; border-collapse: collapse; margin: 1rem 0; font-size: 0.92rem; }}
  th, td {{ border: 1px solid #cbd5e1; padding: 0.5rem 0.6rem; text-align: left; }}
  th {{ background: #1e293b; color: #ffffff; }}
  footer {{ margin-top: 2rem; font-size: 0.82rem; color: #64748b; }}
</style>
</head>
<body>
<h1>K-FAIR 금융 AI 위험평가 보고서 — {name} ({id})</h1>
<div class="summary">
  <div class="card"><div>업권 / AI 유형</div><strong>{sector} / {ai_type}</strong></div>
  <div class="card"><div>내재위험 → 잔여위험</div><strong>{inh:.2} → {res:.2} / 100.0</strong></div>
  <div class="card"><div>정량 등급 → 최종 등급</div><strong class="tier">{base} → {final_tier}</strong></div>
  <div class="card"><div>고영향 AI / 지위</div><strong>{hi} / {role}</strong></div>
</div>
<h2>16개 세부 항목별 평가 결과</h2>
<table>
<thead><tr><th>ID</th><th>항목명</th><th>배점</th><th>노출</th><th>내재</th><th>경감</th><th>잔여</th><th>증적</th></tr></thead>
<tbody>{rows}</tbody>
</table>
<h2>필수 적용 통제</h2>
<ul>{controls}</ul>
{warnings}{matrix}{maturity}<footer>SHA-256 Integrity Digest (Markdown canonical): <code>{digest}</code></footer>
</body>
</html>
"#,
        name = escape_html(&result.service.name),
        id = escape_html(&result.service.usecase_id),
        sector = result.service.sector,
        ai_type = result.service.ai_type,
        inh = result.inherent_total,
        res = result.residual_total,
        base = result.base_tier,
        final_tier = result.final_tier,
        hi = result.high_impact_result.is_high_impact,
        role = result.high_impact_result.provider_role,
        rows = rows,
        controls = controls_html,
        warnings = warnings_html,
        matrix = matrix_html,
        maturity = maturity_html,
        digest = digest,
    )
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Create a formatted multi-sheet Excel (.xlsx) workbook in memory.
pub fn build_excel_workbook_bytes(
    result: &RiskAssessmentResult,
    matrix_report: Option<&MatrixGapReport>,
    bom_report: Option<&SupplyChainRiskReport>,
    maturity_report: Option<&MaturityReport>,
) -> Result<Vec<u8>> {
    let mut wb = Workbook::new();

    let hdr_fmt = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0x1E293B))
        .set_font_color(Color::White)
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::VerticalCenter);
    let title_fmt = Format::new()
        .set_bold()
        .set_font_size(14.0)
        .set_font_color(Color::RGB(0x0F172A));
    let cell_fmt = Format::new()
        .set_border(FormatBorder::Thin)
        .set_text_wrap()
        .set_align(FormatAlign::VerticalCenter);
    let num_fmt = Format::new()
        .set_border(FormatBorder::Thin)
        .set_num_format("0.00")
        .set_align(FormatAlign::VerticalCenter);
    let pct_fmt = Format::new()
        .set_border(FormatBorder::Thin)
        .set_num_format("0.0%")
        .set_align(FormatAlign::VerticalCenter);
    let alert_fmt = Format::new()
        .set_border(FormatBorder::Thin)
        .set_background_color(Color::RGB(0xFEE2E2))
        .set_font_color(Color::RGB(0x991B1B))
        .set_bold();
    let ok_fmt = Format::new()
        .set_border(FormatBorder::Thin)
        .set_background_color(Color::RGB(0xDCFCE7))
        .set_font_color(Color::RGB(0x166534))
        .set_bold();

    // Sheet 1: Risk Assessment Summary & 16 Items
    {
        let ws1 = wb.add_worksheet();
        ws1.set_name("1_Risk_Scoring")?;
        ws1.write_string_with_format(
            0,
            0,
            format!(
                "K-FAIR Risk Assessment: {} ({})",
                result.service.name, result.service.usecase_id
            ),
            &title_fmt,
        )?;

        let summary_rows: Vec<(&str, String)> = vec![
            ("Sector", result.service.sector.to_string()),
            ("AI Type", result.service.ai_type.to_string()),
            (
                "Inherent Risk Total",
                format!("{:.2}", result.inherent_total),
            ),
            (
                "Residual Risk Total",
                format!("{:.2}", result.residual_total),
            ),
            ("Base Tier (25/50/75)", result.base_tier.to_string()),
            (
                "Final Tier (After Overrides)",
                result.final_tier.to_string(),
            ),
            (
                "Korea AI Basic Act Role",
                result.high_impact_result.provider_role.to_string(),
            ),
            (
                "High-Impact AI",
                result.high_impact_result.is_high_impact.to_string(),
            ),
            (
                "Recommended Human Oversight",
                result.recommended_human_oversight.clone(),
            ),
        ];

        for (idx, (k, v)) in summary_rows.iter().enumerate() {
            let r = (idx + 2) as u32;
            ws1.write_string_with_format(r, 0, *k, &hdr_fmt)?;
            let fmt = if k.starts_with("Final Tier") && (v == "HIGH" || v == "CRITICAL") {
                &alert_fmt
            } else {
                &cell_fmt
            };
            ws1.write_string_with_format(r, 1, v, fmt)?;
        }

        let headers = [
            "ID",
            "Principle",
            "Item (KO)",
            "Item (EN)",
            "Max Weight",
            "Exposure",
            "Inherent",
            "Mitigation",
            "Residual",
            "Evidence",
        ];
        let start_row = 13u32;
        for (c_idx, h) in headers.iter().enumerate() {
            ws1.write_string_with_format(start_row, c_idx as u16, *h, &hdr_fmt)?;
        }

        for (idx, it) in result.item_results.iter().enumerate() {
            let r = start_row + 1 + idx as u32;
            ws1.write_string_with_format(r, 0, &it.item_id, &cell_fmt)?;
            ws1.write_string_with_format(r, 1, &it.principle, &cell_fmt)?;
            ws1.write_string_with_format(r, 2, &it.name_ko, &cell_fmt)?;
            ws1.write_string_with_format(r, 3, &it.name_en, &cell_fmt)?;
            ws1.write_number_with_format(r, 4, it.max_weight, &num_fmt)?;
            ws1.write_number_with_format(r, 5, it.exposure_ratio, &pct_fmt)?;
            ws1.write_number_with_format(r, 6, it.inherent_score, &num_fmt)?;
            ws1.write_number_with_format(r, 7, it.mitigation_rate, &pct_fmt)?;
            ws1.write_number_with_format(r, 8, it.residual_score, &num_fmt)?;
            let ev = if it.evidence_ref.is_empty() {
                "-"
            } else {
                &it.evidence_ref
            };
            ws1.write_string_with_format(r, 9, ev, &cell_fmt)?;
        }

        ws1.set_column_width(0, 18.0)?;
        ws1.set_column_width(1, 18.0)?;
        ws1.set_column_width(2, 28.0)?;
        ws1.set_column_width(3, 28.0)?;
        for c in 4..=8 {
            ws1.set_column_width(c, 12.0)?;
        }
        ws1.set_column_width(9, 34.0)?;
    }

    // Sheet 2: 5x6 Matrix
    if let Some(m) = matrix_report {
        let ws2 = wb.add_worksheet();
        ws2.set_name("2_Matrix_5x6")?;
        ws2.write_string_with_format(
            0,
            0,
            format!("K-FAIR 5x6 Matrix Gap Analysis ({:.1}% Ready)", m.readiness_pct),
            &title_fmt,
        )?;
        let m_headers = [
            "Coord",
            "Layer",
            "Stage",
            "Status",
            "Pre-Launch Mandatory",
            "Activity",
            "Owner",
            "Evidence",
        ];
        for (c_idx, h) in m_headers.iter().enumerate() {
            ws2.write_string_with_format(2, c_idx as u16, *h, &hdr_fmt)?;
        }
        for (idx, g) in m.grid.iter().enumerate() {
            let r = (idx + 3) as u32;
            ws2.write_string_with_format(r, 0, &g.coord, &cell_fmt)?;
            ws2.write_string_with_format(r, 1, &g.layer_name, &cell_fmt)?;
            ws2.write_string_with_format(r, 2, &g.stage_label, &cell_fmt)?;
            let s_fmt = match g.status.as_str() {
                "READY" => &ok_fmt,
                "MISSING" => &alert_fmt,
                _ => &cell_fmt,
            };
            ws2.write_string_with_format(r, 3, &g.status, s_fmt)?;
            ws2.write_string_with_format(
                r,
                4,
                if g.pre_launch_mandatory { "YES" } else { "NO" },
                &cell_fmt,
            )?;
            ws2.write_string_with_format(r, 5, &g.activity, &cell_fmt)?;
            ws2.write_string_with_format(r, 6, &g.owner, &cell_fmt)?;
            let ev = if g.evidence.is_empty() {
                &g.expected_evidence
            } else {
                &g.evidence
            };
            ws2.write_string_with_format(r, 7, ev, &cell_fmt)?;
        }
        ws2.set_column_width(0, 10.0)?;
        ws2.set_column_width(1, 22.0)?;
        ws2.set_column_width(2, 22.0)?;
        ws2.set_column_width(3, 14.0)?;
        ws2.set_column_width(4, 14.0)?;
        ws2.set_column_width(5, 42.0)?;
        ws2.set_column_width(6, 28.0)?;
        ws2.set_column_width(7, 28.0)?;
    }

    // Sheet 3: Multi-Framework Crosswalk
    {
        let ws3 = wb.add_worksheet();
        ws3.set_name("3_Crosswalk")?;
        let cw_headers = [
            "ID",
            "FSC Principle",
            "K-FAIR",
            "Korea AI Basic Act",
            "NIST AI RMF",
            "ISO 42001/23894",
            "OECD",
            "EU AI Act",
            "FSB/BIS/IMF",
            "Fed SR 26-2",
        ];
        for (c_idx, h) in cw_headers.iter().enumerate() {
            ws3.write_string_with_format(0, c_idx as u16, *h, &hdr_fmt)?;
        }
        for (idx, row) in get_crosswalk().iter().enumerate() {
            let r = (idx + 1) as u32;
            ws3.write_string_with_format(r, 0, &row.id, &cell_fmt)?;
            ws3.write_string_with_format(r, 1, &row.fsc_principle_ko, &cell_fmt)?;
            ws3.write_string_with_format(r, 2, row.kfair_layers.join(", "), &cell_fmt)?;
            ws3.write_string_with_format(r, 3, &row.korea_ai_basic_act, &cell_fmt)?;
            ws3.write_string_with_format(r, 4, &row.nist_ai_rmf, &cell_fmt)?;
            ws3.write_string_with_format(r, 5, &row.iso_standards, &cell_fmt)?;
            ws3.write_string_with_format(r, 6, &row.oecd_principles, &cell_fmt)?;
            ws3.write_string_with_format(r, 7, &row.eu_ai_act, &cell_fmt)?;
            ws3.write_string_with_format(r, 8, &row.fsb_bis_imf, &cell_fmt)?;
            ws3.write_string_with_format(r, 9, &row.fed_sr_26_2, &cell_fmt)?;
        }
        ws3.set_column_width(0, 8.0)?;
        ws3.set_column_width(1, 22.0)?;
        ws3.set_column_width(2, 10.0)?;
        for c in 3..=9 {
            ws3.set_column_width(c, 30.0)?;
        }
    }

    // Sheet 4: Supply Chain BOM
    if let Some(bom) = bom_report {
        let ws4 = wb.add_worksheet();
        ws4.set_name("4_SupplyChain_BOM")?;
        ws4.write_string_with_format(
            0,
            0,
            "K-FAIR L5 Supply Chain Reconciliation & Common-Cause Concentration",
            &title_fmt,
        )?;
        let kri_rows: [(&str, String); 6] = [
            (
                "subprocessor_unknown_rate_pct",
                format!("{:.1}", bom.kris.subprocessor_unknown_rate_pct),
            ),
            (
                "max_common_cause_concentration_pct",
                format!("{:.1}", bom.kris.max_common_cause_concentration_pct),
            ),
            (
                "mutable_alias_rate_pct",
                format!("{:.1}", bom.kris.mutable_alias_rate_pct),
            ),
            (
                "unverified_backup_rate_pct",
                format!("{:.1}", bom.kris.unverified_backup_rate_pct),
            ),
            (
                "avg_log_completeness_pct",
                format!("{:.1}", bom.kris.avg_log_completeness_pct),
            ),
            (
                "reconciliation_gap_count",
                bom.kris.reconciliation_gap_count.to_string(),
            ),
        ];
        for (idx, (k, v)) in kri_rows.iter().enumerate() {
            let r = (idx + 2) as u32;
            ws4.write_string_with_format(r, 0, *k, &hdr_fmt)?;
            ws4.write_string_with_format(r, 1, v, &cell_fmt)?;
        }
        let f_headers = ["Usecase", "Component", "Category", "Severity", "Detail"];
        for (c_idx, h) in f_headers.iter().enumerate() {
            ws4.write_string_with_format(10, c_idx as u16, *h, &hdr_fmt)?;
        }
        for (idx, f) in bom.reconciliation_findings.iter().enumerate() {
            let r = (idx + 11) as u32;
            ws4.write_string_with_format(r, 0, &f.usecase_id, &cell_fmt)?;
            ws4.write_string_with_format(r, 1, &f.component_id, &cell_fmt)?;
            ws4.write_string_with_format(r, 2, &f.category, &cell_fmt)?;
            let s_fmt = if f.severity == "HIGH" || f.severity == "CRITICAL" {
                &alert_fmt
            } else {
                &cell_fmt
            };
            ws4.write_string_with_format(r, 3, &f.severity, s_fmt)?;
            ws4.write_string_with_format(r, 4, &f.detail, &cell_fmt)?;
        }
        for c in 0..=3 {
            ws4.set_column_width(c, 22.0)?;
        }
        ws4.set_column_width(4, 48.0)?;
    }

    // Sheet 5: Maturity & Board 12-KRI
    if let Some(mat) = maturity_report {
        let ws5 = wb.add_worksheet();
        ws5.set_name("5_Board_KRI_Maturity")?;
        ws5.write_string_with_format(
            0,
            0,
            format!("Board 12-KRI & Maturity ({})", mat.organization_name),
            &title_fmt,
        )?;
        ws5.write_string_with_format(1, 0, "Effective Maturity (Weakest-Link)", &hdr_fmt)?;
        ws5.write_string_with_format(1, 1, &mat.effective_level_name, &alert_fmt)?;
        let k_headers = [
            "KRI ID",
            "Layer",
            "Metric Name",
            "Threshold",
            "Board Trigger Question",
        ];
        for (c_idx, h) in k_headers.iter().enumerate() {
            ws5.write_string_with_format(3, c_idx as u16, *h, &hdr_fmt)?;
        }
        for (idx, k) in mat.board_kris.iter().enumerate() {
            let r = (idx + 4) as u32;
            ws5.write_string_with_format(r, 0, &k.kri_id, &cell_fmt)?;
            ws5.write_string_with_format(r, 1, &k.layer, &cell_fmt)?;
            ws5.write_string_with_format(r, 2, &k.name, &cell_fmt)?;
            ws5.write_string_with_format(r, 3, &k.threshold, &cell_fmt)?;
            ws5.write_string_with_format(r, 4, &k.board_question, &cell_fmt)?;
        }
        ws5.set_column_width(0, 12.0)?;
        ws5.set_column_width(1, 12.0)?;
        ws5.set_column_width(2, 30.0)?;
        ws5.set_column_width(3, 30.0)?;
        ws5.set_column_width(4, 52.0)?;
    }

    wb.save_to_buffer()
        .context("Failed to serialize Excel workbook bytes")
}

#[derive(Serialize)]
struct JsonExportBundle<'a> {
    assessment: &'a RiskAssessmentResult,
    matrix: Option<&'a MatrixGapReport>,
    supply_chain: Option<&'a SupplyChainRiskReport>,
    maturity: Option<&'a MaturityReport>,
    integrity_sha256: String,
}

/// Write report to disk in json, md, html, or xlsx format.
pub fn export_report_file(
    output_path: &Path,
    fmt: &str,
    result: &RiskAssessmentResult,
    matrix_report: Option<&MatrixGapReport>,
    bom_report: Option<&SupplyChainRiskReport>,
    maturity_report: Option<&MaturityReport>,
) -> Result<PathBuf> {
    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    match fmt.to_lowercase().as_str() {
        "json" => {
            let canonical = serde_json::to_vec(result)?;
            let digest = sha256_hex(&canonical);
            let bundle = JsonExportBundle {
                assessment: result,
                matrix: matrix_report,
                supply_chain: bom_report,
                maturity: maturity_report,
                integrity_sha256: digest,
            };
            let text = serde_json::to_string_pretty(&bundle)?;
            fs::write(output_path, text)?;
        }
        "md" | "markdown" => {
            let md = render_assessment_markdown(result, matrix_report, maturity_report);
            fs::write(output_path, md)?;
        }
        "html" => {
            let html = render_assessment_html(result, matrix_report, maturity_report);
            fs::write(output_path, html)?;
        }
        "xlsx" => {
            let bytes =
                build_excel_workbook_bytes(result, matrix_report, bom_report, maturity_report)?;
            fs::write(output_path, bytes)?;
        }
        other => bail!("Unsupported export format: {}", other),
    }

    Ok(output_path.to_path_buf())
}
