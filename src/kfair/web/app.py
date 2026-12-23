"""FastAPI REST API & Interactive Web Dashboard for K-FAIR."""

from __future__ import annotations

from pathlib import Path

from fastapi import FastAPI, HTTPException, Query
from fastapi.responses import HTMLResponse, PlainTextResponse, Response
from pydantic import BaseModel

from kfair import __version__
from kfair.engines.audit import build_audit_plan, get_layer_evidence_catalog
from kfair.engines.bom import analyze_supply_chain
from kfair.engines.crosswalk import query_crosswalk
from kfair.engines.matrix import analyze_matrix_gaps, get_temple_structure
from kfair.engines.maturity import evaluate_maturity
from kfair.engines.scoring import assess_risk, calibrate_assessments
from kfair.engines.sectors import get_all_sectors, get_sector_profile
from kfair.exporters import build_excel_workbook_bytes, render_assessment_markdown
from kfair.models import (
    AIType,
    FinancialSector,
    MatrixCellInput,
    MaturityInput,
    RiskAssessmentInput,
    RiskItemAssessment,
    RiskTier,
    SupplyChainInput,
)
from kfair.presets import (
    PRESET_ASSESSMENTS,
    preset_calibration_pair,
    preset_matrix_conditional_launch,
    preset_maturity_sample,
    preset_supply_chain_drill,
)

STATIC_DIR = Path(__file__).parent / "static"

app = FastAPI(
    title="K-FAIR Financial AI Risk Management API",
    description=(
        "Open-source engine implementing the K-FAIR 5-Layer × 6-Lifecycle Financial AI Risk Framework: "
        "100-pt quantitative scoring, Korea AI Basic Act High-Impact classification, 5×6 matrix gap analysis, "
        "global crosswalk, AI/ML-BOM 3-ledger reconciliation, audit sampling, and Board 12-KRI maturity."
    ),
    version=__version__,
)


class CalibrationPayload(BaseModel):
    usecase_id: str
    first_line_items: list[RiskItemAssessment]
    second_line_items: list[RiskItemAssessment]


class MatrixPayload(BaseModel):
    usecase_id: str
    cells: list[MatrixCellInput]


@app.get("/", response_class=HTMLResponse, include_in_schema=False)
def index() -> HTMLResponse:
    html_path = STATIC_DIR / "index.html"
    return HTMLResponse(html_path.read_text(encoding="utf-8"))


@app.get("/api/health")
def health() -> dict[str, str]:
    return {"status": "ok", "version": __version__, "framework": "K-FAIR"}


@app.get("/api/temple")
def api_temple() -> dict[str, object]:
    return get_temple_structure()


@app.get("/api/presets")
def api_list_presets() -> dict[str, object]:
    return {
        "assessments": {k: fn().model_dump(mode="json") for k, fn in PRESET_ASSESSMENTS.items()},
        "calibration": {
            "usecase_id": preset_calibration_pair()[0],
            "first_line_items": [i.model_dump(mode="json") for i in preset_calibration_pair()[1]],
            "second_line_items": [i.model_dump(mode="json") for i in preset_calibration_pair()[2]],
        },
        "matrix": {
            "usecase_id": preset_matrix_conditional_launch()[0],
            "cells": [c.model_dump(mode="json") for c in preset_matrix_conditional_launch()[1]],
        },
        "supply_chain": preset_supply_chain_drill().model_dump(mode="json"),
        "maturity": preset_maturity_sample().model_dump(mode="json"),
    }


@app.post("/api/assess")
def api_assess(payload: RiskAssessmentInput) -> dict[str, object]:
    return assess_risk(payload).model_dump(mode="json")


@app.post("/api/calibrate")
def api_calibrate(payload: CalibrationPayload) -> dict[str, object]:
    return calibrate_assessments(
        payload.usecase_id, payload.first_line_items, payload.second_line_items
    ).model_dump(mode="json")


@app.post("/api/matrix/analyze")
def api_matrix(payload: MatrixPayload) -> dict[str, object]:
    return analyze_matrix_gaps(payload.usecase_id, payload.cells).model_dump(mode="json")


@app.get("/api/crosswalk")
def api_crosswalk(q: str = Query(default="", description="Filter across any framework")) -> dict[str, object]:
    rows = query_crosswalk(q)
    return {"query": q, "count": len(rows), "rows": rows}


@app.get("/api/sectors")
def api_sectors() -> dict[str, object]:
    sectors = get_all_sectors()
    return {"count": len(sectors), "sectors": sectors}


@app.get("/api/sectors/{sector_id}")
def api_sector_detail(sector_id: str) -> dict[str, object]:
    try:
        sec = FinancialSector(sector_id)
    except ValueError as exc:
        raise HTTPException(status_code=404, detail=f"Unknown sector: {sector_id}") from exc
    return get_sector_profile(sec)


@app.post("/api/bom/analyze")
def api_bom_analyze(payload: SupplyChainInput) -> dict[str, object]:
    return analyze_supply_chain(payload).model_dump(mode="json")


@app.get("/api/audit/plan")
def api_audit_plan(
    ai_type: AIType = AIType.GENERATIVE,
    tier: RiskTier = RiskTier.HIGH,
    population: int = Query(default=10000, ge=1, le=100_000_000),
) -> dict[str, object]:
    return build_audit_plan(ai_type, tier, population_size=population)


@app.get("/api/audit/evidence")
def api_audit_evidence() -> list[dict[str, object]]:
    return get_layer_evidence_catalog()


@app.post("/api/maturity/evaluate")
def api_maturity(payload: MaturityInput) -> dict[str, object]:
    return evaluate_maturity(payload).model_dump(mode="json")


@app.post("/api/export/markdown", response_class=PlainTextResponse)
def api_export_markdown(payload: RiskAssessmentInput) -> PlainTextResponse:
    res = assess_risk(payload)
    uc_id, cells = preset_matrix_conditional_launch()
    mat = analyze_matrix_gaps(uc_id, cells)
    mat_rep = evaluate_maturity(preset_maturity_sample())
    md = render_assessment_markdown(res, mat, mat_rep)
    return PlainTextResponse(
        content=md,
        headers={"Content-Disposition": f'attachment; filename="{res.service.usecase_id}_kfair_report.md"'},
    )


@app.post("/api/export/excel")
def api_export_excel(payload: RiskAssessmentInput) -> Response:
    res = assess_risk(payload)
    uc_id, cells = preset_matrix_conditional_launch()
    mat = analyze_matrix_gaps(uc_id, cells)
    bom_rep = analyze_supply_chain(preset_supply_chain_drill())
    mat_rep = evaluate_maturity(preset_maturity_sample())
    xlsx_bytes = build_excel_workbook_bytes(res, mat, bom_rep, mat_rep)
    return Response(
        content=xlsx_bytes,
        media_type="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        headers={"Content-Disposition": f'attachment; filename="{res.service.usecase_id}_kfair_workbook.xlsx"'},
    )
