"""Built-in realistic sample presets for instant exploration, CLI demos, and Web UI."""

from __future__ import annotations

from datetime import date

from kfair.engines.matrix import build_default_matrix
from kfair.engines.scoring import default_items_for_sector
from kfair.models import (
    AIServiceProfile,
    AIType,
    BOMComponent,
    CellStatus,
    FinancialSector,
    HighImpactInput,
    KFairLayer,
    LifecycleStage,
    MaturityInput,
    MaturityLayerInput,
    OperationalBaselineEntry,
    ReassessmentTriggersInput,
    RecognitionLevel,
    RiskAssessmentInput,
    StabilityTriggersInput,
    SupplyChainInput,
    ThirdPartyEntry,
)


def preset_bank_credit_scoring() -> RiskAssessmentInput:
    """High-Impact Bank Credit Scoring AI (은행 신용평가 AI)."""
    items = default_items_for_sector(FinancialSector.BANKING, exposure_ratio=0.8, mitigation_rate=0.45)
    mitigation_overrides = {
        "LEG-1": (0.9, 0.5, "금소법 적합성·설명의무 점검표 v2.1"),
        "LEG-2": (1.0, 0.4, "고영향 AI 2단계 판정서 초안"),
        "LEG-3": (0.9, 0.6, "신용정보법 제36조의2 대응권 절차서"),
        "REL-2": (0.85, 0.3, "대리변수 상관 분석 진행 중"),
        "REL-3": (0.85, 0.3, "집단별 승인율 격차 리포트"),
        "REL-4": (0.8, 0.5, "SHAP 기반 거절사유 코드 매핑표"),
        "SEC-2": (0.7, 0.6, "이중화 및 수동심사 전환 절차"),
        "SEC-3": (0.6, 0.3, "외부 CB 데이터 위탁계약서"),
    }
    for it in items:
        if it.item_id in mitigation_overrides:
            exp, mit, ev = mitigation_overrides[it.item_id]
            it.exposure_ratio = exp
            it.mitigation_rate = mit
            it.evidence_ref = ev
    return RiskAssessmentInput(
        service=AIServiceProfile(
            usecase_id="AI-BNK-001",
            name="개인신용대출 AI 자동심사·신용평가 시스템",
            sector=FinancialSector.BANKING,
            ai_type=AIType.PREDICTIVE,
            owner_department="리테일여신본부",
            description="비금융 대안정보 및 내부 거래 데이터를 결합하여 신용등급 및 대출 한도를 산출하는 핵심 심사 AI",
        ),
        items=items,
        high_impact=HighImpactInput(
            customer_facing=True,
            developed_in_house_or_commissioned=True,
            in_statutory_domain=True,
            ai_dependency_high=True,
            uses_sensitive_or_proxy_data=True,
            broad_impact_or_high_frequency=True,
            covered_by_credit_info_act=True,
            covered_by_fcp_act=True,
        ),
        stability_triggers=StabilityTriggersInput(
            critical_function_linked=True,
            shared_foundation_or_cloud=False,
        ),
        reassessment_triggers=ReassessmentTriggersInput(
            new_data_sources_added=True,
            last_assessed_date=date(2025, 11, 1),
        ),
    )


def preset_insurance_genai_chatbot() -> RiskAssessmentInput:
    """Insurance Claims GenAI Chatbot (보험금 청구 안내 생성형 AI 챗봇)."""
    items = default_items_for_sector(FinancialSector.INSURANCE, exposure_ratio=0.75, mitigation_rate=0.35)
    for it in items:
        if it.item_id in ("SEC-1", "SEC-3", "SEC-4"):
            it.exposure_ratio = 0.9
            it.mitigation_rate = 0.2
            it.recognition_level = RecognitionLevel.DOCUMENTED
            it.evidence_ref = "보안 정책 초안 (레드티밍 미완료)"
        elif it.item_id in ("REL-1", "REL-4"):
            it.exposure_ratio = 0.85
            it.mitigation_rate = 0.3
            it.evidence_ref = "RAG 약관 검증 샘플링 절차서"
        else:
            it.evidence_ref = "기본 내부통제 점검표"
    return RiskAssessmentInput(
        service=AIServiceProfile(
            usecase_id="AI-INS-004",
            name="보험금 청구 절차 안내 생성형 AI 챗봇 (RAG)",
            sector=FinancialSector.INSURANCE,
            ai_type=AIType.GENERATIVE,
            owner_department="디지털보상혁신팀",
            description="보험 약관 및 청구 가이드를 RAG로 참조해 고객에게 청구 절차와 필요 서류를 안내하는 생성형 AI",
        ),
        items=items,
        high_impact=HighImpactInput(
            customer_facing=True,
            developed_in_house_or_commissioned=False,
            in_statutory_domain=False,
            ai_dependency_high=False,
            uses_sensitive_or_proxy_data=True,
            broad_impact_or_high_frequency=True,
            covered_by_fcp_act=True,
        ),
        stability_triggers=StabilityTriggersInput(
            shared_foundation_or_cloud=True,
            cascading_attack_or_error=False,
        ),
        reassessment_triggers=ReassessmentTriggersInput(
            vendor_base_model_changed=True,
        ),
    )


def preset_autonomous_trading_agent() -> RiskAssessmentInput:
    """Autonomous Wealth/Trading Agent (증권·자산운용 자율 AI 에이전트 — CRITICAL)."""
    items = default_items_for_sector(FinancialSector.SECURITIES, exposure_ratio=0.9, mitigation_rate=0.2)
    for it in items:
        it.evidence_ref = "초기 아키텍처 설계서"
    return RiskAssessmentInput(
        service=AIServiceProfile(
            usecase_id="AI-SEC-009",
            name="자율 포트폴리오 리밸런싱·주문 실행 AI 에이전트",
            sector=FinancialSector.SECURITIES,
            ai_type=AIType.AGENTIC,
            owner_department="퀀트트레이딩본부",
            description="시장 뉴스·공시·호가를 실시간 분석하고 외부 API 도구를 호출해 리밸런싱 주문을 실행하는 AI 에이전트",
            weight_override_approved_by="AI위험관리위원회-2026-04호",
        ),
        items=items,
        high_impact=HighImpactInput(
            customer_facing=True,
            developed_in_house_or_commissioned=True,
            major_functional_modification=True,
            in_statutory_domain=True,
            ai_dependency_high=True,
            broad_impact_or_high_frequency=True,
            covered_by_fcp_act=True,
        ),
        stability_triggers=StabilityTriggersInput(
            critical_function_linked=True,
            shared_foundation_or_cloud=True,
            market_herding_or_correlation=True,
            irreversible_high_speed=True,
            cascading_attack_or_error=True,
        ),
    )


def preset_calibration_pair() -> tuple[str, list, list]:
    """Sample 1st-line vs 2nd-line calibration discrepancy (Card Limit Increase AI)."""
    first_line = default_items_for_sector(FinancialSector.CARD_CREDIT, exposure_ratio=0.6, mitigation_rate=0.5)
    second_line = default_items_for_sector(FinancialSector.CARD_CREDIT, exposure_ratio=0.8, mitigation_rate=0.25)
    # Highlight classic interpretation & recognition discrepancies
    for it in first_line:
        if it.item_id == "LEG-3":
            it.exposure_ratio = 0.2  # "이용 계획 없음"
            it.mitigation_rate = 0.8
        if it.item_id == "REL-2":
            it.mitigation_rate = 0.8  # "절차 문서 완성 = 80% 주장"
    for it in second_line:
        if it.item_id == "LEG-3":
            it.exposure_ratio = 1.0  # "기술적 접근 가능 구조 = 위험 존재"
            it.mitigation_rate = 0.2
        if it.item_id == "REL-2":
            it.mitigation_rate = 0.2  # "첫 실측 모니터링 미실시 = 20% 인정"
    return ("AI-CRD-002", first_line, second_line)


def preset_matrix_conditional_launch() -> tuple[str, list]:
    """3-weeks-before-launch scenario with 13 missing cells (conditional approval demo)."""
    cells = build_default_matrix(CellStatus.READY)
    missing_coords = {
        (KFairLayer.L5, LifecycleStage.S1_PLANNING),
        (KFairLayer.L4, LifecycleStage.S4_IMPLEMENTATION),
        (KFairLayer.L1, LifecycleStage.S4_IMPLEMENTATION),
        (KFairLayer.L5, LifecycleStage.S5_OPERATION),
        (KFairLayer.L4, LifecycleStage.S5_OPERATION),
        (KFairLayer.L1, LifecycleStage.S6_RETIREMENT),
        (KFairLayer.L2, LifecycleStage.S6_RETIREMENT),
        (KFairLayer.L3, LifecycleStage.S6_RETIREMENT),
        (KFairLayer.L4, LifecycleStage.S6_RETIREMENT),
        (KFairLayer.L5, LifecycleStage.S6_RETIREMENT),
    }
    for c in cells:
        if (c.layer, c.stage) in missing_coords:
            c.status = CellStatus.MISSING
            c.evidence = ""
        elif (c.layer, c.stage) == (KFairLayer.L3, LifecycleStage.S3_DEVELOPMENT):
            c.status = CellStatus.PARTIAL
            c.is_inferred = True
    return ("AI-INS-004", cells)


def preset_supply_chain_drill() -> SupplyChainInput:
    """Multi-usecase financial AI supply chain illustrating hidden common-cause concentration & drift."""
    return SupplyChainInput(
        third_party_registry=[
            ThirdPartyEntry(
                usecase_id="AI-BNK-CS",
                component_id="COMP-CS-SAAS",
                vendor_name="FinChat SaaS Inc.",
                service_name="AI 고객상담 플랫폼",
                criticality="HIGH",
                subprocessors_known=False,
                audit_right_in_contract=True,
                exit_clause_defined=False,
            ),
            ThirdPartyEntry(
                usecase_id="AI-BNK-AML",
                component_id="COMP-AML-LLM",
                vendor_name="GlobalCloud AI",
                service_name="AML 조사 초안 LLM API",
                criticality="CRITICAL",
                subprocessors_known=True,
                subprocessors=["Cloud-US-East", "VectorHost-KR"],
                audit_right_in_contract=True,
                exit_clause_defined=True,
            ),
        ],
        bom_components=[
            BOMComponent(
                usecase_id="AI-BNK-CS",
                component_id="COMP-CS-SAAS",
                component_type="foundation_model",
                provider="GlobalCloud AI",
                model_family="Frontier-LLM-4",
                exact_version="frontier-4-latest",
                uses_mutable_alias=True,
                cloud_region="ap-northeast-2",
                control_plane_id="globalcloud-kr-ctrl-01",
                fallback_component_id="COMP-CS-BACKUP",
                fallback_drilled_recently=False,
                fallback_verification_criteria_defined=False,
            ),
            BOMComponent(
                usecase_id="AI-BNK-AML",
                component_id="COMP-AML-LLM",
                component_type="foundation_model",
                provider="GlobalCloud AI",
                model_family="Frontier-LLM-4",
                exact_version="frontier-4-2026-05-01",
                uses_mutable_alias=False,
                cloud_region="ap-northeast-2",
                control_plane_id="globalcloud-kr-ctrl-01",
                fallback_component_id=None,
                fallback_drilled_recently=False,
                fallback_verification_criteria_defined=False,
            ),
            BOMComponent(
                usecase_id="AI-BNK-COMP",
                component_id="COMP-MINWON-LLM",
                component_type="foundation_model",
                provider="GlobalCloud AI",
                model_family="Frontier-LLM-4",
                exact_version="frontier-4-2026-05-01",
                uses_mutable_alias=False,
                cloud_region="ap-northeast-2",
                control_plane_id="globalcloud-kr-ctrl-01",
                fallback_component_id="COMP-MINWON-MANUAL",
                fallback_drilled_recently=True,
                fallback_verification_criteria_defined=True,
            ),
        ],
        operational_baselines=[
            OperationalBaselineEntry(
                usecase_id="AI-BNK-CS",
                component_id="COMP-CS-SAAS",
                active_version="frontier-4-latest",
                required_log_fields_pct=78.0,
            ),
            OperationalBaselineEntry(
                usecase_id="AI-BNK-AML",
                component_id="COMP-AML-LLM",
                active_version="frontier-4-2026-08-15",  # Silent Drift!
                required_log_fields_pct=92.0,
            ),
            OperationalBaselineEntry(
                usecase_id="AI-BNK-SUM",
                component_id="COMP-SHADOW-EMBED",  # Shadow component missing from BOM!
                active_version="embed-v3",
                required_log_fields_pct=45.0,
            ),
        ],
    )


def preset_maturity_sample() -> MaturityInput:
    """Financial Group maturity sample demonstrating Weakest-Link (L5=Level 1) & evidence debt."""
    return MaturityInput(
        organization_name="K-Finance Holding Group",
        include_agentic_extension=True,
        layers=[
            MaturityLayerInput(
                layer=KFairLayer.L1,
                claimed_level=3,
                evidences=["인공지능기본법·금소법 법령 매핑표", "고영향 AI 2단계 판정 실적 12건"],
            ),
            MaturityLayerInput(
                layer=KFairLayer.L2,
                claimed_level=3,
                evidences=["AI 위험관리 내규 3단 체계", "AI 윤리위원회 조건부 승인·부결 의결서 4건"],
            ),
            MaturityLayerInput(
                layer=KFairLayer.L3,
                claimed_level=4,
                evidences=[
                    "전 서비스 100점 정량 위험평가 완료",
                    "1선·2선 캘리브레이션 세션 2회 기록",
                    "PSI/드리프트 상시 모니터링 리포트",
                ],
            ),
            MaturityLayerInput(
                layer=KFairLayer.L4,
                claimed_level=3,
                evidences=["HITL 화면 설계서"],  # Only 1 evidence -> evidence debt downgrade to Lv 2!
            ),
            MaturityLayerInput(
                layer=KFairLayer.L5,
                claimed_level=1,
                evidences=[],  # Weakest link!
            ),
        ],
    )


PRESET_ASSESSMENTS = {
    "bank_credit": preset_bank_credit_scoring,
    "insurance_genai": preset_insurance_genai_chatbot,
    "trading_agent": preset_autonomous_trading_agent,
}
