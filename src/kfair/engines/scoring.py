"""K-FAIR L3 Quantitative Risk Scoring, Residual Risk, Tiering & 2-Line Calibration Engine."""

from __future__ import annotations

from datetime import date

from kfair.engines.high_impact import evaluate_high_impact
from kfair.models import (
    CalibrationItemComparison,
    FinancialSector,
    PrincipleKey,
    RiskAssessmentInput,
    RiskAssessmentResult,
    RiskItemAssessment,
    RiskTier,
    StabilityTriggersInput,
    ValidationGapReport,
)

# Default 16-item, 100-point K-FAIR Risk Budget (Legality 20 / Reliability 30 / Good Faith 20 / Security 30)
DEFAULT_RISK_ITEMS: list[dict[str, object]] = [
    # 1. 합법성 (Legality: 20 pts)
    {
        "item_id": "LEG-1",
        "principle": PrincipleKey.LEGALITY,
        "name_ko": "금융소비자보호법 위반 가능성",
        "name_en": "Financial Consumer Protection Act Exposure",
        "max_weight": 8.0,
    },
    {
        "item_id": "LEG-2",
        "principle": PrincipleKey.LEGALITY,
        "name_ko": "인공지능기본법 준수 위험",
        "name_en": "Korea AI Basic Act Compliance Risk",
        "max_weight": 4.0,
    },
    {
        "item_id": "LEG-3",
        "principle": PrincipleKey.LEGALITY,
        "name_ko": "데이터 관련법(신용정보법·개보법)",
        "name_en": "Data & Credit Information Law Exposure",
        "max_weight": 4.0,
    },
    {
        "item_id": "LEG-4",
        "principle": PrincipleKey.LEGALITY,
        "name_ko": "개별 업권법 위반 가능성",
        "name_en": "Sector-Specific Statutory Exposure",
        "max_weight": 4.0,
    },
    # 2. 신뢰성 (Reliability: 30 pts)
    {
        "item_id": "REL-1",
        "principle": PrincipleKey.RELIABILITY,
        "name_ko": "데이터·산출 품질 위험",
        "name_en": "Data & Output Quality",
        "max_weight": 6.0,
    },
    {
        "item_id": "REL-2",
        "principle": PrincipleKey.RELIABILITY,
        "name_ko": "편향성(Bias) 위험",
        "name_en": "Algorithmic & Data Bias",
        "max_weight": 6.0,
    },
    {
        "item_id": "REL-3",
        "principle": PrincipleKey.RELIABILITY,
        "name_ko": "공정성(Fairness) 위험",
        "name_en": "Outcome Fairness & Proxy Discrimination",
        "max_weight": 6.0,
    },
    {
        "item_id": "REL-4",
        "principle": PrincipleKey.RELIABILITY,
        "name_ko": "설명가능성(Explainability) 부족",
        "name_en": "Explainability & Reason-Code Adequacy",
        "max_weight": 6.0,
    },
    {
        "item_id": "REL-5",
        "principle": PrincipleKey.RELIABILITY,
        "name_ko": "모델 성능·드리프트 위험",
        "name_en": "Model Performance & Drift Risk",
        "max_weight": 6.0,
    },
    # 3. 신의성실 (Good Faith: 20 pts)
    {
        "item_id": "GDF-1",
        "principle": PrincipleKey.GOOD_FAITH,
        "name_ko": "계약·권리 침해 가능성",
        "name_en": "Contractual & Legal Rights Impact",
        "max_weight": 6.0,
    },
    {
        "item_id": "GDF-2",
        "principle": PrincipleKey.GOOD_FAITH,
        "name_ko": "책임 투명성 및 이해상충",
        "name_en": "Accountability Transparency & Conflict of Interest",
        "max_weight": 6.0,
    },
    {
        "item_id": "GDF-3",
        "principle": PrincipleKey.GOOD_FAITH,
        "name_ko": "소비자 보호·구제 방안 미흡",
        "name_en": "Consumer Protection & Redress Gaps",
        "max_weight": 8.0,
    },
    # 4. 보안성 (Security: 30 pts)
    {
        "item_id": "SEC-1",
        "principle": PrincipleKey.SECURITY,
        "name_ko": "AI 보안·공격 취약성",
        "name_en": "AI Security & Adversarial Robustness",
        "max_weight": 8.0,
    },
    {
        "item_id": "SEC-2",
        "principle": PrincipleKey.SECURITY,
        "name_ko": "시스템 안정성·운영복원력",
        "name_en": "Operational Stability & Resilience",
        "max_weight": 8.0,
    },
    {
        "item_id": "SEC-3",
        "principle": PrincipleKey.SECURITY,
        "name_ko": "제3자·위탁관리 위험",
        "name_en": "Third-Party & Outsourcing Risk",
        "max_weight": 8.0,
    },
    {
        "item_id": "SEC-4",
        "principle": PrincipleKey.SECURITY,
        "name_ko": "개인정보·프라이버시 유출 위험",
        "name_en": "Privacy & Data Leakage Risk",
        "max_weight": 6.0,
    },
]

# Optional pre-approved exposure weight profiles by sector (still summing to 100.0)
SECTOR_WEIGHT_ADJUSTMENTS: dict[FinancialSector, dict[str, float]] = {
    FinancialSector.VIRTUAL_ASSET: {
        "LEG-1": 4.0,
        "LEG-4": 8.0,  # 가상자산이용자보호법 비중 상향
        "SEC-1": 10.0,
        "GDF-1": 4.0,
    },
    FinancialSector.SECURITIES: {
        "SEC-2": 10.0,  # 트레이딩 장애/복원력 비중 상향
        "REL-5": 8.0,
        "GDF-3": 6.0,
        "LEG-1": 6.0,
    },
    FinancialSector.FMI: {
        "SEC-2": 12.0,
        "SEC-3": 10.0,
        "GDF-3": 4.0,
        "LEG-1": 6.0,
    },
    FinancialSector.SUPTECH_REGULATOR: {
        "LEG-2": 6.0,
        "REL-4": 8.0,
        "GDF-1": 8.0,
        "LEG-1": 4.0,
        "SEC-3": 6.0,
    },
}

STABILITY_TRIGGER_META: dict[str, dict[str, str]] = {
    "critical_function_linked": {
        "name": "중요 기능 연계 (Critical Function)",
        "action": "출시위원회 상향 심의, 수동·대체 경로(Manual/Fallback) 사전 확보",
    },
    "shared_foundation_or_cloud": {
        "name": "공유 의존·집중 (Shared Dependency)",
        "action": "공급자·모델 다변화, 노출 한도 설정, 감독당국 집중 정보 공유",
    },
    "market_herding_or_correlation": {
        "name": "시장 동조화·수렴 (Market Herding)",
        "action": "속도·규모 한도, 서킷브레이커(Circuit Breaker) 및 반대 신호 검증 적용",
    },
    "irreversible_high_speed": {
        "name": "고속·비가역 실행 (Speed & Irreversibility)",
        "action": "사전 승인 관문, 실행 지연(Cooling-off), 긴급정지(Kill-Switch) 및 단계적 자동화",
    },
    "low_substitutability": {
        "name": "대체 곤란성 (Low Substitutability)",
        "action": "출구전략·최소 서비스 모드(Minimum Viable Ops)·데이터/프롬프트 이전권 확보",
    },
    "cascading_attack_or_error": {
        "name": "공격·오류 전파 (Cascading Propagation)",
        "action": "격리 단위 축소, 모델 버전 고정(Pinning), 변경 검증 및 영향범위 역조회 체계 구축",
    },
}

TIER_CONTROLS: dict[RiskTier, list[str]] = {
    RiskTier.LOW: [
        "[공통 기본] 출시 전 경감조치 확인 및 기본 검증",
        "[공통 기본] 인벤토리 등재 및 운영 모니터링·정기 보고",
        "[완화 적용] 승인 절차 간소화 및 문서화 범위 축소 (통제 면제 불가)",
    ],
    RiskTier.MEDIUM: [
        "[기본 통제] 내규 기반 위험관리·독립 검증 수행",
        "[기본 통제] 성능·편향·드리프트 정기 모니터링 및 임계치 관리",
        "[기본 통제] 전담조직 적정성 검토 및 12개월 주기 재평가",
    ],
    RiskTier.HIGH: [
        "[강화 통제] AI 윤리위원회(또는 위험관리위원회) 사전 승인 필수",
        "[강화 통제] 독립 제2선 또는 외부 전문/인증기관 사후·독립 검증",
        "[강화 통제] 실질적 인간 개입(HITL), 오버라이드 사유 기록 및 긴급정지(Kill-Switch) 필수",
        "[강화 통제] 고빈도 모니터링, 레드티밍 및 백업모형 전환훈련 수행",
        "[강화 통제] AI/ML-BOM 등록 및 상세 설명·고객 이의제기 절차 구비",
    ],
    RiskTier.CRITICAL: [
        "[최고 통제] 위원회 심의를 통한 상품·서비스 출시 여부 자체 재검토 (Go / No-Go)",
        "[최고 통제] 고위험(HIGH) 전체 통제 + 노출 한도·단계적 출시(Canary/Shadow) 의무화",
        "[최고 통제] 이사회 보고 및 감독당국 사전 협의·정보공유 검토",
        "[최고 통제] 전면 수동 복귀 경로 및 최소 서비스 모드(BCP) 검증 완료 전 출시 보류",
    ],
}

TIER_RANK: dict[RiskTier, int] = {
    RiskTier.LOW: 0,
    RiskTier.MEDIUM: 1,
    RiskTier.HIGH: 2,
    RiskTier.CRITICAL: 3,
}


def default_items_for_sector(
    sector: FinancialSector | None = None,
    exposure_ratio: float = 0.7,
    mitigation_rate: float = 0.3,
) -> list[RiskItemAssessment]:
    """Build the 16-item risk assessment template with optional sector exposure weights."""
    adjustments = SECTOR_WEIGHT_ADJUSTMENTS.get(sector, {}) if sector else {}
    items: list[RiskItemAssessment] = []
    for raw in DEFAULT_RISK_ITEMS:
        item_id = str(raw["item_id"])
        weight = float(adjustments.get(item_id, raw["max_weight"]))
        items.append(
            RiskItemAssessment(
                item_id=item_id,
                principle=PrincipleKey(raw["principle"]),
                name_ko=str(raw["name_ko"]),
                name_en=str(raw["name_en"]),
                max_weight=weight,
                exposure_ratio=exposure_ratio,
                mitigation_rate=mitigation_rate,
            )
        )
    return items


def score_to_tier(residual_score: float) -> RiskTier:
    """Apply K-FAIR 25 / 50 / 75 threshold cutoffs."""
    if residual_score < 25.0:
        return RiskTier.LOW
    if residual_score < 50.0:
        return RiskTier.MEDIUM
    if residual_score < 75.0:
        return RiskTier.HIGH
    return RiskTier.CRITICAL


def evaluate_stability_triggers(triggers: StabilityTriggersInput) -> list[dict[str, str]]:
    """Return all triggered L5 financial stability qualitative veto items."""
    active: list[dict[str, str]] = []
    for field_name, meta in STABILITY_TRIGGER_META.items():
        if getattr(triggers, field_name, False):
            active.append({"trigger": field_name, "name": meta["name"], "action": meta["action"]})
    return active


def assess_risk(inp: RiskAssessmentInput, today: date | None = None) -> RiskAssessmentResult:
    """Run the full K-FAIR quantitative risk scoring, tiering, and override engine."""
    today = today or date.today()

    # Check total budget weight integrity
    total_weight = round(sum(it.max_weight for it in inp.items), 2)
    judgment_flags: list[str] = []
    if abs(total_weight - 100.0) > 0.01:
        judgment_flags.append(
            f"배점 합계가 100점이 아닙니다({total_weight}점). 평가 착수 전 위원회 승인 여부를 확인하세요."
        )

    # Check if default weights were customized without governance reference
    default_weights = {str(x["item_id"]): float(x["max_weight"]) for x in DEFAULT_RISK_ITEMS}
    weights_modified = any(
        abs(it.max_weight - default_weights.get(it.item_id, it.max_weight)) > 0.01
        for it in inp.items
    )
    if weights_modified and not inp.service.weight_override_approved_by:
        judgment_flags.append(
            "기본 배점(20/30/20/30)이 변경되었으나 평가 전 위원회 승인 근거(weight_override_approved_by)가 누락되었습니다."
        )

    principle_breakdown: dict[str, dict[str, float]] = {
        p.value: {"max_weight": 0.0, "inherent": 0.0, "residual": 0.0, "mitigation_pct": 0.0}
        for p in PrincipleKey
    }
    item_results: list[dict[str, object]] = []

    inherent_total = 0.0
    residual_total = 0.0

    for it in inp.items:
        inh = it.inherent_score
        res = it.residual_score
        eff_mit = it.effective_mitigation
        inherent_total += inh
        residual_total += res

        pb = principle_breakdown[it.principle.value]
        pb["max_weight"] = round(pb["max_weight"] + it.max_weight, 2)
        pb["inherent"] = round(pb["inherent"] + inh, 2)
        pb["residual"] = round(pb["residual"] + res, 2)

        if eff_mit >= 0.5 and not it.evidence_ref.strip():
            judgment_flags.append(
                f"[{it.item_id} {it.name_ko}] 경감 이행률 {int(eff_mit * 100)}% 주장 대비 증적 참조(evidence_ref)가 비어 있습니다."
            )
        if it.judgment_note.strip():
            judgment_flags.append(f"[{it.item_id} 판단 신고] {it.judgment_note.strip()}")

        item_results.append(
            {
                "item_id": it.item_id,
                "principle": it.principle.value,
                "name_ko": it.name_ko,
                "name_en": it.name_en,
                "max_weight": it.max_weight,
                "exposure_ratio": it.exposure_ratio,
                "inherent_score": inh,
                "mitigation_rate": eff_mit,
                "residual_score": res,
                "evidence_ref": it.evidence_ref,
            }
        )

    for pb in principle_breakdown.values():
        if pb["inherent"] > 0:
            pb["mitigation_pct"] = round((1.0 - pb["residual"] / pb["inherent"]) * 100.0, 1)

    inherent_total = round(inherent_total, 2)
    residual_total = round(residual_total, 2)
    mitigation_reduction = round(inherent_total - residual_total, 2)

    base_tier = score_to_tier(residual_total)
    final_tier = base_tier
    overrides: list[str] = []

    # Override Rule 1: Korea AI Basic Act High-Impact AI -> minimum HIGH
    hi_result = evaluate_high_impact(inp.high_impact)
    if hi_result.is_high_impact and TIER_RANK[final_tier] < TIER_RANK[RiskTier.HIGH]:
        final_tier = RiskTier.HIGH
        overrides.append(
            f"규칙 1 (고영향 AI 자동 편입): 정량 등급({base_tier.value})에서 최소 HIGH 등급으로 자동 상향"
        )

    # Override Rule 2: L5 Financial Stability Qualitative Triggers -> CRITICAL / Launch Review
    active_stability = evaluate_stability_triggers(inp.stability_triggers)
    if len(active_stability) >= 2 or (
        len(active_stability) == 1
        and (
            inp.stability_triggers.irreversible_high_speed
            or inp.stability_triggers.market_herding_or_correlation
        )
    ):
        if TIER_RANK[final_tier] < TIER_RANK[RiskTier.CRITICAL]:
            final_tier = RiskTier.CRITICAL
        overrides.append(
            f"규칙 2 (금융안정 정성 트리거 {len(active_stability)}건 작동): 점수와 무관하게 출시 재검토(CRITICAL) 상향"
        )
    elif len(active_stability) == 1:
        if TIER_RANK[final_tier] < TIER_RANK[RiskTier.HIGH]:
            final_tier = RiskTier.HIGH
        overrides.append(
            f"규칙 2 (금융안정 정성 트리거 1건 작동: {active_stability[0]['name']}): 최소 HIGH 및 위원회 의견서 상향"
        )

    # Override Rule 3: Re-assessment triggers & 12-month expiry check
    rt = inp.reassessment_triggers
    active_reassess: list[str] = []
    if rt.model_or_version_changed:
        active_reassess.append("모델 또는 버전 교체")
    if rt.new_data_sources_added:
        active_reassess.append("신규 학습·참조 데이터 추가")
    if rt.customer_or_channel_expanded:
        active_reassess.append("대상 고객군 또는 제공 채널 확장")
    if rt.output_delivery_changed:
        active_reassess.append("산출물 전달 경로·의사결정 연계 방식 변경")
    if rt.vendor_base_model_changed:
        active_reassess.append("외부 벤더 기반 모델(Foundation Model) 변경")
    if rt.drift_threshold_breached:
        active_reassess.append("데이터/개념 드리프트(PSI 등) 임계치 초과")
    if rt.last_assessed_date is not None:
        days_elapsed = (today - rt.last_assessed_date).days
        if days_elapsed >= rt.expiry_months * 30:
            active_reassess.append(
                f"정기 재평가 시효 경과 ({days_elapsed}일 경과 / 기준 {rt.expiry_months}개월)"
            )

    oversight_map = {
        RiskTier.LOW: "HIC (Human-in-Command) / 사후 모니터링",
        RiskTier.MEDIUM: "HOTL (Human-on-the-Loop) / 임계치 경보 및 샘플 검토",
        RiskTier.HIGH: "HITL (Human-in-the-Loop) / 사전·실시간 개입, 오버라이드 로그 & Kill-Switch 필수",
        RiskTier.CRITICAL: "강화 HITL + 위원회 출시 재검토 + 이중 승인 관문 + 수동 백업 의무화",
    }

    return RiskAssessmentResult(
        service=inp.service,
        inherent_total=inherent_total,
        residual_total=residual_total,
        mitigation_reduction=mitigation_reduction,
        principle_breakdown=principle_breakdown,
        item_results=item_results,
        base_tier=base_tier,
        final_tier=final_tier,
        tier_overrides_applied=overrides,
        high_impact_result=hi_result,
        active_stability_triggers=active_stability,
        active_reassessment_triggers=active_reassess,
        required_controls=TIER_CONTROLS[final_tier],
        recommended_human_oversight=oversight_map[final_tier],
        judgment_audit_flags=judgment_flags,
    )


def calibrate_assessments(
    usecase_id: str,
    first_line_items: list[RiskItemAssessment],
    second_line_items: list[RiskItemAssessment],
) -> ValidationGapReport:
    """Decompose scoring discrepancies between 1st-line (business) and 2nd-line (risk org).

    Uses exact additive Shapley-style decomposition of:
      R2 - R1 = (I2 - I1) * (1 - (m1 + m2)/2) + ((I1 + I2)/2) * (m1 - m2)
    so:
      - interpretation_gap = difference caused by inherent exposure interpretation
      - mitigation_recognition_gap = difference caused by mitigation implementation rate recognition
    """
    map1 = {it.item_id: it for it in first_line_items}
    map2 = {it.item_id: it for it in second_line_items}
    all_ids = list(dict.fromkeys([*map1.keys(), *map2.keys()]))

    comparisons: list[CalibrationItemComparison] = []
    sum_r1 = 0.0
    sum_r2 = 0.0
    sum_interp = 0.0
    sum_mit = 0.0

    for item_id in all_ids:
        a = map1.get(item_id)
        b = map2.get(item_id)
        if a is None or b is None:
            continue
        i1, i2 = a.inherent_score, b.inherent_score
        m1, m2 = a.effective_mitigation, b.effective_mitigation
        r1, r2 = a.residual_score, b.residual_score

        total_gap = round(r2 - r1, 2)
        interp_gap = round((i2 - i1) * (1.0 - (m1 + m2) / 2.0), 2)
        mit_gap = round(((i1 + i2) / 2.0) * (m1 - m2), 2)

        if abs(total_gap) < 0.01:
            cause = "일치"
        elif abs(interp_gap) > abs(mit_gap) * 1.2:
            cause = "문항 해석 격차 (Exposure 해석 차이)"
        elif abs(mit_gap) > abs(interp_gap) * 1.2:
            cause = "경감 이행률 인정 격차 (인정 기준서 차이)"
        else:
            cause = "복합 격차 (해석 + 이행률)"

        sum_r1 += r1
        sum_r2 += r2
        sum_interp += interp_gap
        sum_mit += mit_gap

        comparisons.append(
            CalibrationItemComparison(
                item_id=item_id,
                name_ko=a.name_ko,
                first_line_residual=r1,
                second_line_residual=r2,
                total_gap=total_gap,
                interpretation_gap=interp_gap,
                mitigation_recognition_gap=mit_gap,
                dominant_cause=cause,
            )
        )

    sum_r1 = round(sum_r1, 2)
    sum_r2 = round(sum_r2, 2)
    sum_interp = round(sum_interp, 2)
    sum_mit = round(sum_mit, 2)
    t1 = score_to_tier(sum_r1)
    t2 = score_to_tier(sum_r2)

    recs: list[str] = []
    if abs(sum_interp) >= 3.0:
        recs.append(
            "문항 해석 격차가 큽니다: '이용 계획 없음'이 아닌 '기술적 접근·발생 가능 구조' 기준으로 채점 기준서를 명문화하세요."
        )
    if abs(sum_mit) >= 3.0:
        recs.append(
            "경감 이행률 인정 격차가 큽니다: 문서 수립(20%)·시범 운영(50%)·실측 로그 확보(80%)·독립 검증(100%)의 사전 인정 기준서를 위원회 승인 후 적용하세요."
        )
    if t1 != t2:
        recs.append(
            f"등급 불일치 발생({t1.value} vs {t2.value}): 2단 검증 구조에 따라 전담조직 검증안({t2.value})을 기준으로 캘리브레이션 세션을 개최하고 이견 이력을 보존하세요."
        )
    if not recs:
        recs.append("1선과 2선 평가 간 유의미한 격차가 없습니다. 캘리브레이션 결과를 기준선으로 보관하세요.")

    return ValidationGapReport(
        usecase_id=usecase_id,
        first_line_total=sum_r1,
        second_line_total=sum_r2,
        total_score_gap=round(sum_r2 - sum_r1, 2),
        first_line_tier=t1,
        second_line_tier=t2,
        tier_mismatch=t1 != t2,
        interpretation_gap_sum=sum_interp,
        mitigation_gap_sum=sum_mit,
        item_comparisons=comparisons,
        calibration_recommendations=recs,
    )
