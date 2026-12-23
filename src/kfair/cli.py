"""Rich CLI interface for K-FAIR Financial AI Risk Management Toolkit."""

from __future__ import annotations

import json
from pathlib import Path

import click
import uvicorn
import yaml
from rich.console import Console
from rich.panel import Panel
from rich.table import Table

from kfair import __version__
from kfair.engines.audit import build_audit_plan
from kfair.engines.bom import analyze_supply_chain
from kfair.engines.crosswalk import query_crosswalk
from kfair.engines.matrix import analyze_matrix_gaps
from kfair.engines.maturity import evaluate_maturity
from kfair.engines.scoring import assess_risk, calibrate_assessments
from kfair.engines.sectors import get_all_sectors, get_sector_profile
from kfair.exporters import export_report_file
from kfair.models import AIType, FinancialSector, RiskAssessmentInput, RiskTier
from kfair.presets import (
    PRESET_ASSESSMENTS,
    preset_calibration_pair,
    preset_matrix_conditional_launch,
    preset_maturity_sample,
    preset_supply_chain_drill,
)

console = Console()


def _tier_style(tier: RiskTier) -> str:
    return {
        RiskTier.LOW: "bold green",
        RiskTier.MEDIUM: "bold yellow",
        RiskTier.HIGH: "bold red",
        RiskTier.CRITICAL: "bold white on red",
    }[tier]


def _load_assessment_input(preset: str | None, input_file: Path | None) -> RiskAssessmentInput:
    if input_file is not None:
        raw_text = input_file.read_text(encoding="utf-8")
        data = yaml.safe_load(raw_text) if input_file.suffix.lower() in (".yml", ".yaml") else json.loads(raw_text)
        return RiskAssessmentInput.model_validate(data)
    preset_key = preset or "bank_credit"
    if preset_key not in PRESET_ASSESSMENTS:
        raise click.BadParameter(f"Unknown preset '{preset_key}'. Choose from: {', '.join(PRESET_ASSESSMENTS)}")
    return PRESET_ASSESSMENTS[preset_key]()


@click.group()
@click.version_option(version=__version__, prog_name="kfair")
def main() -> None:
    """K-FAIR: Open-Source Financial AI Risk Management, Governance & Audit CLI."""


@main.command()
@click.option("--preset", type=click.Choice(list(PRESET_ASSESSMENTS.keys())), default="bank_credit", help="Built-in sample service preset.")
@click.option("--input", "input_file", type=click.Path(exists=True, path_type=Path), default=None, help="JSON/YAML assessment input file.")
@click.option("--json-out", is_flag=True, help="Print raw JSON output.")
def assess(preset: str, input_file: Path | None, json_out: bool) -> None:
    """Run K-FAIR quantitative risk scoring (100-pt), High-Impact AI check & 25/50/75 tiering."""
    inp = _load_assessment_input(preset, input_file)
    res = assess_risk(inp)

    if json_out:
        click.echo(json.dumps(res.model_dump(mode="json"), ensure_ascii=False, indent=2))
        return

    style = _tier_style(res.final_tier)
    console.print(
        Panel.fit(
            f"[bold]{res.service.name}[/bold] (`{res.service.usecase_id}`)\n"
            f"업권: {res.service.sector.value} | AI 유형: {res.service.ai_type.value}\n"
            f"내재위험: [cyan]{res.inherent_total:.2f}[/cyan] → 잔여위험: [bold]{res.residual_total:.2f}[/bold] / 100.0\n"
            f"정량 등급: {res.base_tier.value} → 최종 확정 등급: [{style}] {res.final_tier.value} [/{style}]\n"
            f"인공지능기본법: 지위=[bold]{res.high_impact_result.provider_role.value}[/bold] | 고영향 AI=[bold]{res.high_impact_result.is_high_impact}[/bold]\n"
            f"권장 인적 개입: {res.recommended_human_oversight}",
            title="K-FAIR L3 위험평가 결과",
        )
    )

    tbl = Table(title="4대 정량 원칙별 배점 및 잔여위험")
    tbl.add_column("원칙", style="bold")
    tbl.add_column("배점", justify="right")
    tbl.add_column("내재위험", justify="right")
    tbl.add_column("잔여위험", justify="right", style="bold")
    tbl.add_column("경감률", justify="right", style="green")
    for k, v in res.principle_breakdown.items():
        tbl.add_row(k, f"{v['max_weight']:.1f}", f"{v['inherent']:.2f}", f"{v['residual']:.2f}", f"{v['mitigation_pct']:.1f}%")
    console.print(tbl)

    if res.tier_overrides_applied:
        console.print("\n[bold red]등급 상향·거부권 규칙 작동:[/bold red]")
        for ov in res.tier_overrides_applied:
            console.print(f"  • {ov}")

    console.print("\n[bold]필수 적용 통제:[/bold]")
    for ctrl in res.required_controls:
        console.print(f"  ✓ {ctrl}")


@main.command()
@click.option("--json-out", is_flag=True, help="Print raw JSON output.")
def calibrate(json_out: bool) -> None:
    """Compare 1st-line (business) vs 2nd-line (risk org) evaluations & decompose scoring gaps."""
    uc_id, first_line, second_line = preset_calibration_pair()
    report = calibrate_assessments(uc_id, first_line, second_line)
    if json_out:
        click.echo(json.dumps(report.model_dump(mode="json"), ensure_ascii=False, indent=2))
        return

    console.print(
        Panel.fit(
            f"유스케이스: [bold]{report.usecase_id}[/bold]\n"
            f"1선(사업부) 잔여위험: {report.first_line_total:.2f} ({report.first_line_tier.value})\n"
            f"2선(전담조직) 잔여위험: {report.second_line_total:.2f} ({report.second_line_tier.value})\n"
            f"총 격차: [bold red]{report.total_score_gap:+.2f}점[/bold red] "
            f"(문항 해석 격차: {report.interpretation_gap_sum:+.2f} | 경감 이행률 인정 격차: {report.mitigation_gap_sum:+.2f})",
            title="K-FAIR 1선 vs 2선 캘리브레이션 격차 분해",
        )
    )
    tbl = Table(title="항목별 격차 분해")
    tbl.add_column("ID")
    tbl.add_column("항목명")
    tbl.add_column("1선", justify="right")
    tbl.add_column("2선", justify="right")
    tbl.add_column("해석 격차", justify="right")
    tbl.add_column("이행률 격차", justify="right")
    tbl.add_column("주원인")
    for item in report.item_comparisons:
        if abs(item.total_gap) >= 0.5:
            tbl.add_row(
                item.item_id,
                item.name_ko,
                f"{item.first_line_residual:.2f}",
                f"{item.second_line_residual:.2f}",
                f"{item.interpretation_gap:+.2f}",
                f"{item.mitigation_recognition_gap:+.2f}",
                item.dominant_cause,
            )
    console.print(tbl)


@main.command()
@click.option("--json-out", is_flag=True, help="Print raw JSON output.")
def matrix(json_out: bool) -> None:
    """Analyze the K-FAIR 5x6 (30-cell) matrix gaps & draft conditional approval."""
    uc_id, cells = preset_matrix_conditional_launch()
    report = analyze_matrix_gaps(uc_id, cells)
    if json_out:
        click.echo(json.dumps(report.model_dump(mode="json"), ensure_ascii=False, indent=2))
        return

    console.print(
        Panel.fit(
            f"유스케이스: [bold]{report.usecase_id}[/bold]\n"
            f"전체 준비도: [bold cyan]{report.readiness_pct}%[/bold cyan] "
            f"(완료 {report.ready_cells} / 부분 {report.partial_cells} / 공백 {report.missing_cells})\n"
            f"출시 전 필수 보완: [bold red]{len(report.pre_launch_blockers)}건[/bold red] | "
            f"출시 후 60일 보완: [yellow]{len(report.post_launch_60d_items)}건[/yellow]\n"
            f"권고: {report.recommendation}",
            title="K-FAIR 5×6 매트릭스 공백 분석",
        )
    )
    for clause in report.committee_resolution_draft:
        console.print(f"  • {clause}")


@main.command()
@click.option("-q", "--query", default="", help="Search term (e.g., 'MEASURE 2', '42001', 'FSB', '금융안정').")
@click.option("--json-out", is_flag=True, help="Print raw JSON output.")
def crosswalk(query: str, json_out: bool) -> None:
    """Bidirectional crosswalk translator across FSC 7 Principles, NIST, ISO, OECD, EU, FSB, SR 26-2."""
    rows = query_crosswalk(query)
    if json_out:
        click.echo(json.dumps(rows, ensure_ascii=False, indent=2))
        return

    tbl = Table(title=f"K-FAIR 글로벌 표준 크로스워크 (검색어: '{query or '전체'}', {len(rows)}건)")
    tbl.add_column("금융위 원칙", style="bold")
    tbl.add_column("K-FAIR", style="cyan")
    tbl.add_column("NIST AI RMF")
    tbl.add_column("ISO 42001/23894")
    tbl.add_column("FSB · BIS · IMF")
    for r in rows:
        tbl.add_row(
            str(r["fsc_principle_ko"]),
            ", ".join(r["kfair_layers"]),
            str(r["nist_ai_rmf"]),
            str(r["iso_standards"]),
            str(r["fsb_bis_imf"]),
        )
    console.print(tbl)


@main.command()
@click.argument("sector_name", required=False, default=None)
def sector(sector_name: str | None) -> None:
    """Inspect risk profile, laws & controls for any of the 12 financial sectors."""
    if not sector_name:
        tbl = Table(title="K-FAIR 12개 금융 업권 목록")
        tbl.add_column("코드", style="cyan")
        tbl.add_column("업권명", style="bold")
        tbl.add_column("핵심 영역")
        tbl.add_column("중점 계층")
        for s in get_all_sectors():
            tbl.add_row(
                str(s["sector"]),
                str(s["name_ko"]),
                ", ".join(s["focus_areas"]),
                ", ".join(s["priority_layers"]),
            )
        console.print(tbl)
        return

    sec = FinancialSector(sector_name)
    prof = get_sector_profile(sec)
    console.print(Panel.fit(f"[bold]{prof['name_ko']}[/bold]\n핵심 법령: {', '.join(prof['key_laws'])}", title="업권 프로파일"))
    console.print("[bold red]주요 위험 요인:[/bold red]")
    for r in prof["top_risks"]:
        console.print(f"  • {r}")
    console.print("\n[bold green]핵심 통제 방안:[/bold green]")
    for c in prof["key_controls"]:
        console.print(f"  ✓ {c}")


@main.command()
@click.option("--json-out", is_flag=True, help="Print raw JSON output.")
def bom(json_out: bool) -> None:
    """Reconcile 3rd-party registry, AI/ML-BOM & operational baseline; detect SPOFs & L5 KRIs."""
    report = analyze_supply_chain(preset_supply_chain_drill())
    if json_out:
        click.echo(json.dumps(report.model_dump(mode="json"), ensure_ascii=False, indent=2))
        return

    console.print(Panel.fit("\n".join(f"{k}: [bold]{v}[/bold]" for k, v in report.kris.items()), title="L5 공급망 KRI"))
    tbl = Table(title="3장부(계약·BOM·운영기준선) 대사 발견사항")
    tbl.add_column("유스케이스")
    tbl.add_column("구성요소")
    tbl.add_column("유형", style="bold yellow")
    tbl.add_column("심각도", style="bold red")
    tbl.add_column("상세")
    for f in report.reconciliation_findings:
        tbl.add_row(f["usecase_id"], f["component_id"], f["category"], f["severity"], f["detail"])
    console.print(tbl)


@main.command()
@click.option("--ai-type", type=click.Choice([t.value for t in AIType]), default="generative")
@click.option("--tier", type=click.Choice([t.value for t in RiskTier]), default="HIGH")
@click.option("--population", type=int, default=10000, help="Population size for sampling design.")
def audit(ai_type: str, tier: str, population: int) -> None:
    """Generate Chapter 13 AI-type control test plan & 4-mode hybrid sampling design."""
    plan = build_audit_plan(AIType(ai_type), RiskTier(tier), population_size=population)
    samp = plan["hybrid_sampling_design"]
    console.print(
        Panel.fit(
            f"AI 유형: [bold]{plan['name_ko']}[/bold] | 위험등급: [bold red]{plan['risk_tier']}[/bold red]\n"
            f"모집단 단위: {plan['population_unit']} (규모: {population:,}건)\n"
            f"권장 표본 총계: [bold cyan]{samp['total_planned_cases']}건[/bold cyan] "
            f"(무작위 {samp['random_sample']['count']} / 위험층화 {samp['risk_stratified_sample']['count']} / "
            f"예외판단 {samp['exception_judgment_sample']['count']} / 적대적시험 {samp['adversarial_test_cases']['count']})\n"
            f"{samp['irreversible_guidance']}",
            title="K-FAIR 운영보증 · 감사 표본 설계",
        )
    )


@main.command()
@click.option("--json-out", is_flag=True, help="Print raw JSON output.")
def maturity(json_out: bool) -> None:
    """Evaluate L1-L5 weakest-link maturity, 18-month roadmap & Board 3-slide briefing pack."""
    report = evaluate_maturity(preset_maturity_sample())
    if json_out:
        click.echo(json.dumps(report.model_dump(mode="json"), ensure_ascii=False, indent=2))
        return

    console.print(
        Panel.fit(
            f"조직: [bold]{report.organization_name}[/bold]\n"
            f"실효 성숙도 (최저 계층 기준): [bold red]{report.effective_level_name}[/bold red]\n"
            f"최약 계층: {', '.join(report.weakest_layers)} | 증거 부채 경고: {len(report.evidence_debt_warnings)}건",
            title="K-FAIR 조직 성숙도 진단 (Ch. 28)",
        )
    )
    for w in report.evidence_debt_warnings:
        console.print(f"  [yellow]⚠ {w}[/yellow]")
    for slide in report.board_3slide_pack:
        console.print(f"\n[bold cyan]Slide {slide['slide']}: {slide['title']}[/bold cyan]")
        console.print(f"  {slide['key_message']}")


@main.command("export")
@click.option("--preset", type=click.Choice(list(PRESET_ASSESSMENTS.keys())), default="bank_credit")
@click.option("--format", "fmt", type=click.Choice(["md", "json", "xlsx"]), default="xlsx")
@click.option("-o", "--output", type=click.Path(path_type=Path), required=True)
def export_cmd(preset: str, fmt: str, output: Path) -> None:
    """Export full K-FAIR assessment workbook to Excel (.xlsx), Markdown (.md), or JSON."""
    res = assess_risk(PRESET_ASSESSMENTS[preset]())
    uc_id, cells = preset_matrix_conditional_launch()
    mat = analyze_matrix_gaps(uc_id, cells)
    bom_rep = analyze_supply_chain(preset_supply_chain_drill())
    mat_rep = evaluate_maturity(preset_maturity_sample())
    saved = export_report_file(output, fmt, res, mat, bom_rep, mat_rep)
    console.print(f"[bold green]✓ Exported K-FAIR report ({fmt}) to:[/bold green] {saved}")


@main.command()
@click.option("--host", default="127.0.0.1", show_default=True)
@click.option("--port", default=8000, type=int, show_default=True)
def serve(host: str, port: int) -> None:
    """Launch the K-FAIR interactive Web Dashboard & FastAPI REST API."""
    console.print(f"[bold cyan]Starting K-FAIR Web Dashboard & API at http://{host}:{port}[/bold cyan]")
    uvicorn.run("kfair.web.app:app", host=host, port=port, reload=False)


if __name__ == "__main__":
    main()
