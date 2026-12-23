"""Integration tests for FastAPI REST endpoints, exporters, and Click CLI."""

from __future__ import annotations

from pathlib import Path

from click.testing import CliRunner
from fastapi.testclient import TestClient

from kfair.cli import main as cli_main
from kfair.presets import (
    preset_bank_credit_scoring,
    preset_calibration_pair,
    preset_matrix_conditional_launch,
    preset_maturity_sample,
    preset_supply_chain_drill,
)
from kfair.web.app import app

client = TestClient(app)


def test_api_health_and_dashboard_html() -> None:
    r = client.get("/api/health")
    assert r.status_code == 200
    assert r.json()["status"] == "ok"

    home = client.get("/")
    assert home.status_code == 200
    assert "K-FAIR" in home.text


def test_api_all_core_endpoints() -> None:
    assert client.get("/api/temple").status_code == 200
    assert client.get("/api/presets").status_code == 200
    assert client.get("/api/crosswalk?q=NIST").json()["count"] >= 1
    assert client.get("/api/sectors").json()["count"] == 12
    assert client.get("/api/sectors/banking").status_code == 200
    assert client.get("/api/sectors/nonexistent").status_code == 404
    assert client.get("/api/audit/plan?ai_type=agentic&tier=CRITICAL").status_code == 200
    assert len(client.get("/api/audit/evidence").json()) == 5

    assess_payload = preset_bank_credit_scoring().model_dump(mode="json")
    r_assess = client.post("/api/assess", json=assess_payload)
    assert r_assess.status_code == 200
    assert r_assess.json()["final_tier"] in ("HIGH", "CRITICAL")

    uc_id, l1, l2 = preset_calibration_pair()
    r_cal = client.post(
        "/api/calibrate",
        json={
            "usecase_id": uc_id,
            "first_line_items": [i.model_dump(mode="json") for i in l1],
            "second_line_items": [i.model_dump(mode="json") for i in l2],
        },
    )
    assert r_cal.status_code == 200
    assert r_cal.json()["tier_mismatch"] is True

    m_id, cells = preset_matrix_conditional_launch()
    r_mat = client.post(
        "/api/matrix/analyze",
        json={"usecase_id": m_id, "cells": [c.model_dump(mode="json") for c in cells]},
    )
    assert r_mat.status_code == 200
    assert r_mat.json()["total_cells"] == 30

    r_bom = client.post("/api/bom/analyze", json=preset_supply_chain_drill().model_dump(mode="json"))
    assert r_bom.status_code == 200
    assert r_bom.json()["kris"]["reconciliation_gap_count"] >= 1

    r_matu = client.post("/api/maturity/evaluate", json=preset_maturity_sample().model_dump(mode="json"))
    assert r_matu.status_code == 200
    assert r_matu.json()["effective_level"] == 1


def test_api_export_markdown_and_excel() -> None:
    payload = preset_bank_credit_scoring().model_dump(mode="json")
    r_md = client.post("/api/export/markdown", json=payload)
    assert r_md.status_code == 200
    assert "# K-FAIR 금융 AI 위험평가 보고서" in r_md.text

    r_xlsx = client.post("/api/export/excel", json=payload)
    assert r_xlsx.status_code == 200
    # XLSX files are ZIP archives starting with PK\x03\x04
    assert r_xlsx.content[:4] == b"PK\x03\x04"


def test_cli_commands_and_exports(tmp_path: Path) -> None:
    runner = CliRunner()
    assert runner.invoke(cli_main, ["assess", "--preset", "bank_credit"]).exit_code == 0
    assert runner.invoke(cli_main, ["calibrate"]).exit_code == 0
    assert runner.invoke(cli_main, ["matrix"]).exit_code == 0
    assert runner.invoke(cli_main, ["crosswalk", "-q", "FSB"]).exit_code == 0
    assert runner.invoke(cli_main, ["sector", "banking"]).exit_code == 0
    assert runner.invoke(cli_main, ["bom"]).exit_code == 0
    assert runner.invoke(cli_main, ["audit", "--ai-type", "agentic", "--tier", "HIGH"]).exit_code == 0
    assert runner.invoke(cli_main, ["maturity"]).exit_code == 0

    for fmt, ext in [("json", "json"), ("md", "md"), ("xlsx", "xlsx")]:
        out_file = tmp_path / f"report.{ext}"
        res = runner.invoke(
            cli_main,
            ["export", "--preset", "insurance_genai", "--format", fmt, "-o", str(out_file)],
        )
        assert res.exit_code == 0
        assert out_file.exists() and out_file.stat().st_size > 100
