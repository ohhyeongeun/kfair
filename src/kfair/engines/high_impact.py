"""Korea AI Basic Act Operator Classification & 2-Stage High-Impact AI Evaluator."""

from __future__ import annotations

from kfair.models import HighImpactInput, HighImpactResult, ProviderRole


def classify_provider_role(inp: HighImpactInput) -> ProviderRole:
    """3-gate operator classification flow under Korea AI Basic Act."""
    if not inp.customer_facing:
        return ProviderRole.INTERNAL_ONLY

    is_dev = (
        inp.developed_in_house_or_commissioned
        or inp.large_scale_training_or_arch_change
        or inp.major_functional_modification
    )
    if is_dev and inp.customer_facing:
        # Financial institution developing and directly delivering service holds both roles
        return ProviderRole.BOTH if inp.developed_in_house_or_commissioned else ProviderRole.DEVELOPER
    return ProviderRole.DEPLOYER


def evaluate_high_impact(inp: HighImpactInput) -> HighImpactResult:
    """Evaluate Korea AI Basic Act statutory High-Impact AI status (2-stage procedure)."""
    role = classify_provider_role(inp)

    stage2_factors: list[str] = []
    if inp.ai_dependency_high:
        stage2_factors.append("의사결정 AI 의존도 높음 (자동 승인 또는 형식적 인간 승인)")
    if inp.uses_sensitive_or_proxy_data:
        stage2_factors.append("민감정보 또는 차별 유발 대리변수(proxy) 사용/미검증")
    if inp.broad_impact_or_high_frequency:
        stage2_factors.append("서비스 대상 규모·활용 빈도·기능 복잡도 중대")

    # Stage 1 (statutory domain) AND at least one substantive Stage 2 trigger
    is_high_impact = bool(inp.in_statutory_domain and len(stage2_factors) >= 1)

    obligations: list[dict[str, str]] = []
    if is_high_impact:
        obligations = [
            {
                "id": "OBL-1",
                "title": "위험관리방안 수립·운영 (Risk Management Plan)",
                "detail": "전 수명주기 위험 식별·평가·경감 체계 수립 및 이행 기록 유지",
            },
            {
                "id": "OBL-2",
                "title": "설명 방안 수립·시행 (Explainability Mechanism)",
                "detail": "최종 결과, 주요 기준 및 학습데이터 개요에 대한 기술적·절차적 설명 제공",
            },
            {
                "id": "OBL-3",
                "title": "이용자 보호 방안 수립·운영 (User Protection & Redress)",
                "detail": "사전 고지, 이의제기 절차, 피해 구제 채널 및 책임자 지정",
            },
            {
                "id": "OBL-4",
                "title": "사람의 관리·감독 (Human Oversight)",
                "detail": "실질적 인적 개입(HITL), 오버라이드 및 긴급정지(Kill-Switch) 보장",
            },
            {
                "id": "OBL-5",
                "title": "안전성·신뢰성 확보 조치 문서화·보존 (Documentation & Retention)",
                "detail": "영향평가, 검증 보고서, 로그 및 변경 이력의 체계적 보관",
            },
        ]
    elif inp.customer_facing:
        obligations = [
            {
                "id": "GEN-1",
                "title": "사전 고지 및 투명성 (AI Usage Transparency)",
                "detail": "고객 대면 AI 서비스 활용 사실 및 생성형 결과물 표시 의무 검토",
            },
            {
                "id": "GEN-2",
                "title": "자율 위험평가 및 내부통제 (Voluntary RMF Baseline)",
                "detail": "금융분야 AI 가이드라인에 따른 자체 위험평가 및 기본 통제 적용",
            },
        ]

    substitutions: list[str] = []
    if is_high_impact and inp.covered_by_credit_info_act:
        substitutions.append(
            "신용정보법 제36조의2(자동화평가 대응권·설명요구권) 이행 증적으로 기본법 설명·이용자보호 책무 갈음 가능 (면제가 아닌 업권법 경로 이행으로 문서화 필수)"
        )
    if is_high_impact and inp.covered_by_fcp_act:
        substitutions.append(
            "금융소비자보호법(설명의무·적합성·불완전판매 방지·분쟁조정) 이행 증적으로 기본법 이용자 보호 책무 연계 이행 가능"
        )

    if is_high_impact:
        warning = (
            "[고영향 AI 자동 고위험 편입] 법적 지위(고영향)는 자체 위험평가 점수보다 우선합니다. "
            "정량 점수가 50점 미만이라도 최소 '고위험(HIGH)' 등급 및 강화 통제가 의무 적용됩니다."
        )
    else:
        warning = (
            "예비 판정 결과 고영향 AI 미해당(또는 내부 전용). "
            "모델 변경·채널 확장·파인튜닝 시 사업자 지위 및 고영향 여부를 재판정하고 준법감시 확인을 받으세요."
        )

    return HighImpactResult(
        provider_role=role,
        is_high_impact=is_high_impact,
        stage1_domain_match=inp.in_statutory_domain,
        stage2_substantive_factors=stage2_factors,
        statutory_obligations=obligations,
        sector_law_substitutions=substitutions,
        compliance_warning=warning,
    )
