"""Unit tests for all K-FAIR analytical engines."""

from __future__ import annotations

from datetime import date

import pytest

from kfair.engines.audit import build_audit_plan, get_layer_evidence_catalog
from kfair.engines.bom import analyze_supply_chain
from kfair.engines.crosswalk import get_crosswalk, query_crosswalk
from kfair.engines.high_impact import evaluate_high_impact
from kfair.engines.matrix import analyze_matrix_gaps, build_default_matrix, get_temple_structure
from kfair.engines.maturity import evaluate_maturity
from kfair.engines.scoring import (
    assess_risk,
    calibrate_assessments,
    default_items_for_sector,
    score_to_tier,
)
from kfair.engines.sectors import get_all_sectors, get_sector_profile
from kfair.models import (
    AIServiceProfile,
    AIType,
    CellStatus,
    FinancialSector,
    HighImpactInput,
    KFairLayer,
    MaturityInput,
    MaturityLayerInput,
    ProviderRole,
    ReassessmentTriggersInput,
    RiskAssessmentInput,
    RiskTier,
)
from kfair.presets import (
    preset_autonomous_trading_agent,
    preset_bank_credit_scoring,
    preset_calibration_pair,
    preset_matrix_conditional_launch,
    preset_maturity_sample,
    preset_supply_chain_drill,
)


def test_default_weight_budget_equals_100() -> None:
    items = default_items_for_sector()
    assert len(items) == 16
    assert round(sum(i.max_weight for i in items), 2) == 100.0

    for sec in (
        FinancialSector.VIRTUAL_ASSET,
        FinancialSector.SECURITIES,
        FinancialSector.FMI,
        FinancialSector.SUPTECH_REGULATOR,
    ):
        sec_items = default_items_for_sector(sec)
        assert round(sum(i.max_weight for i in sec_items), 2) == 100.0


@pytest.mark.parametrize(
    ("score", "expected"),
    [
        (0.0, RiskTier.LOW),
        (24.99, RiskTier.LOW),
        (25.0, RiskTier.MEDIUM),
        (49.99, RiskTier.MEDIUM),
        (50.0, RiskTier.HIGH),
        (74.99, RiskTier.HIGH),
        (75.0, RiskTier.CRITICAL),
        (100.0, RiskTier.CRITICAL),
    ],
)
def test_tier_thresholds_25_50_75(score: float, expected: RiskTier) -> None:
    assert score_to_tier(score) == expected


def test_high_impact_ai_auto_upgrades_low_score_to_high() -> None:
    # Even if residual score is very low (<25), statutory High-Impact AI MUST elevate to HIGH
    items = default_items_for_sector(FinancialSector.BANKING, exposure_ratio=0.3, mitigation_rate=0.5)
    inp = RiskAssessmentInput(
        service=AIServiceProfile(
            usecase_id="AI-TEST-HI",
            name="Low-Score High-Impact Loan AI",
            sector=FinancialSector.BANKING,
            ai_type=AIType.PREDICTIVE,
        ),
        items=items,
        high_impact=HighImpactInput(
            customer_facing=True,
            developed_in_house_or_commissioned=True,
            in_statutory_domain=True,
            ai_dependency_high=True,
            covered_by_credit_info_act=True,
        ),
    )
    res = assess_risk(inp)
    assert res.residual_total < 25.0
    assert res.base_tier == RiskTier.LOW
    assert res.final_tier == RiskTier.HIGH
    assert res.high_impact_result.is_high_impact is True
    assert res.high_impact_result.provider_role == ProviderRole.BOTH
    assert any("신용정보법" in s for s in res.high_impact_result.sector_law_substitutions)


def test_stability_triggers_veto_to_critical() -> None:
    res = assess_risk(preset_autonomous_trading_agent())
    assert res.final_tier == RiskTier.CRITICAL
    assert len(res.active_stability_triggers) >= 3


def test_reassessment_12_month_expiry_trigger() -> None:
    inp = preset_bank_credit_scoring()
    inp.reassessment_triggers = ReassessmentTriggersInput(
        last_assessed_date=date(2025, 1, 1),
        expiry_months=12,
    )
    res = assess_risk(inp, today=date(2026, 6, 1))
    assert any("시효 경과" in t for t in res.active_reassessment_triggers)


def test_two_line_calibration_additive_decomposition() -> None:
    uc_id, first_line, second_line = preset_calibration_pair()
    report = calibrate_assessments(uc_id, first_line, second_line)
    assert report.second_line_total > report.first_line_total
    assert abs((report.interpretation_gap_sum + report.mitigation_gap_sum) - report.total_score_gap) < 0.25
    assert report.tier_mismatch is True


def test_matrix_5x6_gap_analysis_and_temple() -> None:
    uc_id, cells = preset_matrix_conditional_launch()
    assert len(cells) == 30
    report = analyze_matrix_gaps(uc_id, cells)
    assert report.total_cells == 30
    assert len(report.pre_launch_blockers) >= 1
    assert len(report.committee_resolution_draft) >= 2

    all_ready = build_default_matrix(CellStatus.READY)
    ok_rep = analyze_matrix_gaps("AI-READY", all_ready)
    assert ok_rep.readiness_pct == 100.0
    assert len(ok_rep.pre_launch_blockers) == 0

    temple = get_temple_structure()
    assert len(temple["layers"]) == 5


def test_crosswalk_bidirectional_search() -> None:
    all_rows = get_crosswalk()
    assert len(all_rows) == 7

    nist_hits = query_crosswalk("MEASURE 2")
    assert len(nist_hits) >= 1
    assert any("신뢰성" in str(r["fsc_principle_ko"]) for r in nist_hits)

    fsb_hits = query_crosswalk("FSB 4대 취약점")
    assert len(fsb_hits) == 1
    assert "L5" in fsb_hits[0]["kfair_layers"]


def test_all_12_financial_sectors_present() -> None:
    sectors = get_all_sectors()
    assert len(sectors) == 12
    for sec in FinancialSector:
        prof = get_sector_profile(sec)
        assert prof["sector"] == sec.value
        assert len(prof["top_risks"]) >= 3
        assert len(prof["key_controls"]) >= 3


def test_supply_chain_3_ledger_reconciliation_and_spof() -> None:
    report = analyze_supply_chain(preset_supply_chain_drill())
    categories = {f["category"] for f in report.reconciliation_findings}
    assert any("운영 미승인 변경" in c for c in categories)
    assert any("구성 누락" in c for c in categories)
    assert any("재위탁 불명" in c for c in categories)
    assert len(report.single_points_of_failure) >= 1
    assert len(report.mutable_alias_violations) >= 1
    assert len(report.resilience_drill_scenarios) == 6


def test_audit_plan_and_evidence_catalog() -> None:
    ev = get_layer_evidence_catalog()
    assert len(ev) == 5

    for ai_type in AIType:
        plan = build_audit_plan(ai_type, RiskTier.HIGH, population_size=5000)
        assert plan["hybrid_sampling_design"]["total_planned_cases"] > 0


def test_maturity_weakest_link_and_evidence_gating() -> None:
    rep = evaluate_maturity(preset_maturity_sample())
    assert rep.effective_level == 1
    assert "L5" in rep.weakest_layers
    assert len(rep.evidence_debt_warnings) >= 1  # L4 downgraded due to insufficient evidence
    assert len(rep.roadmap_18m) == 4
    assert len(rep.board_kris) == 12
    assert len(rep.board_3slide_pack) == 3

    # Also verify no-evidence high claims get downgraded
    empty_claims = MaturityInput(
        layers=[MaturityLayerInput(layer=lyr, claimed_level=5, evidences=[]) for lyr in KFairLayer]
    )
    rep2 = evaluate_maturity(empty_claims)
    assert rep2.effective_level == 1
    assert len(rep2.evidence_debt_warnings) == 5


def test_high_impact_internal_only_role() -> None:
    res = evaluate_high_impact(HighImpactInput(customer_facing=False, developed_in_house_or_commissioned=True))
    assert res.provider_role == ProviderRole.INTERNAL_ONLY
    assert res.is_high_impact is False
