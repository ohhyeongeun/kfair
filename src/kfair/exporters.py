"""Exporters for K-FAIR reports: Markdown, JSON, and formatted multi-sheet Excel (.xlsx)."""

from __future__ import annotations

import io
import json
from pathlib import Path

import xlsxwriter

from kfair.engines.crosswalk import get_crosswalk
from kfair.models import (
    MatrixGapReport,
    MaturityReport,
    RiskAssessmentResult,
    SupplyChainRiskReport,
)


def render_assessment_markdown(
    result: RiskAssessmentResult,
    matrix_report: MatrixGapReport | None = None,
    maturity_report: MaturityReport | None = None,
) -> str:
    """Render a structured K-FAIR Markdown report suitable for committee packets or Git."""
    lines: list[str] = [
        f"# K-FAIR 금융 AI 위험평가 보고서 — {result.service.name} (`{result.service.usecase_id}`)",
        "",
        "## 1. 종합 판정 요약 (Executive Summary)",
        f"- **업권 / AI 유형**: `{result.service.sector.value}` / `{result.service.ai_type.value}`",
        f"- **담당 부서**: {result.service.owner_department}",
        f"- **내재위험 합계**: `{result.inherent_total:.2f}` / 100.00",
        f"- **경감 효과**: `-{result.mitigation_reduction:.2f}`",
        f"- **잔여위험 총점**: **`{result.residual_total:.2f}`** / 100.00",
        f"- **정량 기준 등급**: `{result.base_tier.value}` → **최종 확정 등급**: **`{result.final_tier.value}`**",
        f"- **권장 인적 개입 수준**: {result.recommended_human_oversight}",
        f"- **인공지능기본법 사업자 지위**: `{result.high_impact_result.provider_role.value}` | **고영향 AI 해당**: `{result.high_impact_result.is_high_impact}`",
        "",
    ]

    if result.tier_overrides_applied:
        lines.append("### 등급 상향·거부권 규칙 작동 내역")
        for ov in result.tier_overrides_applied:
            lines.append(f"- {ov}")
        lines.append("")

    lines.extend(
        [
            "## 2. 4대 정량 원칙별 배점 및 잔여위험",
            "| 원칙 | 배점 | 내재위험 | 잔여위험 | 경감률(%) |",
            "|---|---:|---:|---:|---:|",
        ]
    )
    for p_key, vals in result.principle_breakdown.items():
        lines.append(
            f"| {p_key} | {vals['max_weight']:.1f} | {vals['inherent']:.2f} | {vals['residual']:.2f} | {vals['mitigation_pct']:.1f}% |"
        )
    lines.append("")

    lines.extend(
        [
            "## 3. 16개 세부 항목별 평가 결과",
            "| ID | 항목명 | 배점 | 노출비율 | 내재위험 | 경감률 | 잔여위험 | 증적 참조 |",
            "|---|---|---:|---:|---:|---:|---:|---|",
        ]
    )
    for item in result.item_results:
        lines.append(
            f"| {item['item_id']} | {item['name_ko']} | {item['max_weight']:.1f} | "
            f"{item['exposure_ratio'] * 100:.0f}% | {item['inherent_score']:.2f} | "
            f"{item['mitigation_rate'] * 100:.0f}% | **{item['residual_score']:.2f}** | {item['evidence_ref'] or '-'} |"
        )
    lines.append("")

    lines.append("## 4. 등급별 필수 통제 요구사항")
    for ctrl in result.required_controls:
        lines.append(f"- {ctrl}")
    lines.append("")

    if result.active_stability_triggers:
        lines.append("## 5. L5 금융안정 정성 트리거 작동 현황")
        for st in result.active_stability_triggers:
            lines.append(f"- **{st['name']}**: {st['action']}")
        lines.append("")

    if result.active_reassessment_triggers:
        lines.append("## 6. 재평가 트리거 경보")
        for rt in result.active_reassessment_triggers:
            lines.append(f"- {rt}")
        lines.append("")

    if result.judgment_audit_flags:
        lines.append("## 7. 판단 개입 및 검증 유의사항 (Self-Declared Audit Flags)")
        for flag in result.judgment_audit_flags:
            lines.append(f"- {flag}")
        lines.append("")

    if matrix_report is not None:
        lines.extend(
            [
                "## 8. K-FAIR 5×6 매트릭스 공백 분석",
                f"- **준비도**: `{matrix_report.readiness_pct}%` (완료 {matrix_report.ready_cells} / 부분 {matrix_report.partial_cells} / 공백 {matrix_report.missing_cells})",
                f"- **심의 권고**: {matrix_report.recommendation}",
                "",
                "### 위원회 의결 주문 초안",
            ]
        )
        for clause in matrix_report.committee_resolution_draft:
            lines.append(f"- {clause}")
        lines.append("")

    if maturity_report is not None:
        lines.extend(
            [
                f"## 9. 조직 성숙도 및 이사회 3장 요약 ({maturity_report.organization_name})",
                f"- **실효 성숙도 (최저 계층 기준)**: **{maturity_report.effective_level_name}** (최약 계층: {', '.join(maturity_report.weakest_layers)})",
                "",
            ]
        )
        for slide in maturity_report.board_3slide_pack:
            lines.append(f"### Slide {slide['slide']}: {slide['title']}")
            lines.append(f"> {slide['key_message']}")
            for b in slide["bullets"]:
                lines.append(f"- {b}")
            lines.append("")

    return "\n".join(lines)


def build_excel_workbook_bytes(
    result: RiskAssessmentResult,
    matrix_report: MatrixGapReport | None = None,
    bom_report: SupplyChainRiskReport | None = None,
    maturity_report: MaturityReport | None = None,
) -> bytes:
    """Create a formatted multi-sheet Excel (.xlsx) workbook in memory."""
    buf = io.BytesIO()
    wb = xlsxwriter.Workbook(buf, {"in_memory": True})

    hdr_fmt = wb.add_format(
        {"bold": True, "bg_color": "#1E293B", "font_color": "#FFFFFF", "border": 1, "valign": "vcenter"}
    )
    title_fmt = wb.add_format({"bold": True, "font_size": 14, "font_color": "#0F172A"})
    cell_fmt = wb.add_format({"border": 1, "text_wrap": True, "valign": "vcenter"})
    num_fmt = wb.add_format({"border": 1, "num_format": "0.00", "valign": "vcenter"})
    pct_fmt = wb.add_format({"border": 1, "num_format": "0.0%", "valign": "vcenter"})
    alert_fmt = wb.add_format({"border": 1, "bg_color": "#FEE2E2", "font_color": "#991B1B", "bold": True})
    ok_fmt = wb.add_format({"border": 1, "bg_color": "#DCFCE7", "font_color": "#166534", "bold": True})

    # Sheet 1: Risk Assessment Summary & 16 Items
    ws1 = wb.add_worksheet("1_Risk_Scoring")
    ws1.write(0, 0, f"K-FAIR Risk Assessment: {result.service.name} ({result.service.usecase_id})", title_fmt)

    summary_rows = [
        ("Sector", result.service.sector.value),
        ("AI Type", result.service.ai_type.value),
        ("Inherent Risk Total", result.inherent_total),
        ("Residual Risk Total", result.residual_total),
        ("Base Tier (25/50/75)", result.base_tier.value),
        ("Final Tier (After Overrides)", result.final_tier.value),
        ("Korea AI Basic Act Role", result.high_impact_result.provider_role.value),
        ("High-Impact AI", str(result.high_impact_result.is_high_impact)),
        ("Recommended Human Oversight", result.recommended_human_oversight),
    ]
    for r_idx, (k, v) in enumerate(summary_rows, start=2):
        ws1.write(r_idx, 0, k, hdr_fmt)
        fmt = alert_fmt if k.startswith("Final Tier") and v in ("HIGH", "CRITICAL") else cell_fmt
        ws1.write(r_idx, 1, v, fmt)

    headers = ["ID", "Principle", "Item (KO)", "Item (EN)", "Max Weight", "Exposure", "Inherent", "Mitigation", "Residual", "Evidence"]
    start_row = 13
    for c_idx, h in enumerate(headers):
        ws1.write(start_row, c_idx, h, hdr_fmt)

    for idx, it in enumerate(result.item_results, start=start_row + 1):
        ws1.write(idx, 0, it["item_id"], cell_fmt)
        ws1.write(idx, 1, it["principle"], cell_fmt)
        ws1.write(idx, 2, it["name_ko"], cell_fmt)
        ws1.write(idx, 3, it["name_en"], cell_fmt)
        ws1.write(idx, 4, it["max_weight"], num_fmt)
        ws1.write(idx, 5, it["exposure_ratio"], pct_fmt)
        ws1.write(idx, 6, it["inherent_score"], num_fmt)
        ws1.write(idx, 7, it["mitigation_rate"], pct_fmt)
        ws1.write(idx, 8, it["residual_score"], num_fmt)
        ws1.write(idx, 9, it["evidence_ref"] or "-", cell_fmt)

    ws1.set_column(0, 1, 18)
    ws1.set_column(2, 3, 28)
    ws1.set_column(4, 8, 12)
    ws1.set_column(9, 9, 34)

    # Sheet 2: 5x6 Matrix (if provided)
    if matrix_report is not None:
        ws2 = wb.add_worksheet("2_Matrix_5x6")
        ws2.write(0, 0, f"K-FAIR 5x6 Matrix Gap Analysis ({matrix_report.readiness_pct}% Ready)", title_fmt)
        m_headers = ["Coord", "Layer", "Stage", "Status", "Pre-Launch Mandatory", "Activity", "Owner", "Evidence"]
        for c_idx, h in enumerate(m_headers):
            ws2.write(2, c_idx, h, hdr_fmt)
        for idx, g in enumerate(matrix_report.grid, start=3):
            ws2.write(idx, 0, g["coord"], cell_fmt)
            ws2.write(idx, 1, g["layer_name"], cell_fmt)
            ws2.write(idx, 2, g["stage_label"], cell_fmt)
            s_fmt = ok_fmt if g["status"] == "READY" else (alert_fmt if g["status"] == "MISSING" else cell_fmt)
            ws2.write(idx, 3, g["status"], s_fmt)
            ws2.write(idx, 4, "YES" if g["pre_launch_mandatory"] else "NO", cell_fmt)
            ws2.write(idx, 5, g["activity"], cell_fmt)
            ws2.write(idx, 6, g["owner"], cell_fmt)
            ws2.write(idx, 7, g["evidence"] or g["expected_evidence"], cell_fmt)
        ws2.set_column(0, 0, 10)
        ws2.set_column(1, 2, 22)
        ws2.set_column(3, 4, 14)
        ws2.set_column(5, 5, 42)
        ws2.set_column(6, 7, 28)

    # Sheet 3: Multi-Framework Crosswalk
    ws3 = wb.add_worksheet("3_Crosswalk")
    cw_headers = ["ID", "FSC Principle", "K-FAIR", "Korea AI Basic Act", "NIST AI RMF", "ISO 42001/23894", "OECD", "EU AI Act", "FSB/BIS/IMF", "Fed SR 26-2"]
    for c_idx, h in enumerate(cw_headers):
        ws3.write(0, c_idx, h, hdr_fmt)
    for idx, row in enumerate(get_crosswalk(), start=1):
        ws3.write(idx, 0, row["id"], cell_fmt)
        ws3.write(idx, 1, row["fsc_principle_ko"], cell_fmt)
        ws3.write(idx, 2, ", ".join(row["kfair_layers"]), cell_fmt)
        ws3.write(idx, 3, row["korea_ai_basic_act"], cell_fmt)
        ws3.write(idx, 4, row["nist_ai_rmf"], cell_fmt)
        ws3.write(idx, 5, row["iso_standards"], cell_fmt)
        ws3.write(idx, 6, row["oecd_principles"], cell_fmt)
        ws3.write(idx, 7, row["eu_ai_act"], cell_fmt)
        ws3.write(idx, 8, row["fsb_bis_imf"], cell_fmt)
        ws3.write(idx, 9, row["fed_sr_26_2"], cell_fmt)
    ws3.set_column(0, 0, 8)
    ws3.set_column(1, 1, 22)
    ws3.set_column(2, 2, 10)
    ws3.set_column(3, 9, 30)

    # Sheet 4: Supply Chain BOM (if provided)
    if bom_report is not None:
        ws4 = wb.add_worksheet("4_SupplyChain_BOM")
        ws4.write(0, 0, "K-FAIR L5 Supply Chain Reconciliation & Common-Cause Concentration", title_fmt)
        for r_idx, (k, v) in enumerate(bom_report.kris.items(), start=2):
            ws4.write(r_idx, 0, k, hdr_fmt)
            ws4.write(r_idx, 1, v, cell_fmt)
        f_headers = ["Usecase", "Component", "Category", "Severity", "Detail"]
        for c_idx, h in enumerate(f_headers):
            ws4.write(10, c_idx, h, hdr_fmt)
        for idx, f in enumerate(bom_report.reconciliation_findings, start=11):
            ws4.write(idx, 0, f["usecase_id"], cell_fmt)
            ws4.write(idx, 1, f["component_id"], cell_fmt)
            ws4.write(idx, 2, f["category"], cell_fmt)
            ws4.write(idx, 3, f["severity"], alert_fmt if f["severity"] in ("HIGH", "CRITICAL") else cell_fmt)
            ws4.write(idx, 4, f["detail"], cell_fmt)
        ws4.set_column(0, 3, 22)
        ws4.set_column(4, 4, 48)

    # Sheet 5: Maturity & Board 12-KRI (if provided)
    if maturity_report is not None:
        ws5 = wb.add_worksheet("5_Board_KRI_Maturity")
        ws5.write(0, 0, f"Board 12-KRI & Maturity ({maturity_report.organization_name})", title_fmt)
        ws5.write(1, 0, "Effective Maturity (Weakest-Link)", hdr_fmt)
        ws5.write(1, 1, maturity_report.effective_level_name, alert_fmt)
        k_headers = ["KRI ID", "Layer", "Metric Name", "Threshold", "Board Trigger Question"]
        for c_idx, h in enumerate(k_headers):
            ws5.write(3, c_idx, h, hdr_fmt)
        for idx, k in enumerate(maturity_report.board_kris, start=4):
            ws5.write(idx, 0, k["kri_id"], cell_fmt)
            ws5.write(idx, 1, k["layer"], cell_fmt)
            ws5.write(idx, 2, k["name"], cell_fmt)
            ws5.write(idx, 3, k["threshold"], cell_fmt)
            ws5.write(idx, 4, k["board_question"], cell_fmt)
        ws5.set_column(0, 1, 12)
        ws5.set_column(2, 3, 30)
        ws5.set_column(4, 4, 52)

    wb.close()
    return buf.getvalue()


def export_report_file(
    output_path: Path,
    fmt: str,
    result: RiskAssessmentResult,
    matrix_report: MatrixGapReport | None = None,
    bom_report: SupplyChainRiskReport | None = None,
    maturity_report: MaturityReport | None = None,
) -> Path:
    """Write report to disk in json, md, or xlsx format."""
    output_path.parent.mkdir(parents=True, exist_ok=True)
    fmt = fmt.lower()
    if fmt == "json":
        payload = {
            "assessment": result.model_dump(mode="json"),
            "matrix": matrix_report.model_dump(mode="json") if matrix_report else None,
            "supply_chain": bom_report.model_dump(mode="json") if bom_report else None,
            "maturity": maturity_report.model_dump(mode="json") if maturity_report else None,
        }
        output_path.write_text(json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8")
    elif fmt in ("md", "markdown"):
        md = render_assessment_markdown(result, matrix_report, maturity_report)
        output_path.write_text(md, encoding="utf-8")
    elif fmt == "xlsx":
        data = build_excel_workbook_bytes(result, matrix_report, bom_report, maturity_report)
        output_path.write_bytes(data)
    else:
        raise ValueError(f"Unsupported export format: {fmt}")
    return output_path
