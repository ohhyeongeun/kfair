"""K-FAIR Chapter 13 Operational Assurance, Evidence Architecture & Audit Sampling Engine."""

from __future__ import annotations

import math

from kfair.models import AIType, KFairLayer, RiskTier

LAYER_EVIDENCE_CATALOG: dict[KFairLayer, dict[str, object]] = {
    KFairLayer.L1: {
        "layer": "L1",
        "name_ko": "가치·합법성",
        "core_assertion": "적용 법규·권리·이해상충·구제기준이 실제 의사결정에 반영되었다.",
        "minimum_evidence": [
            "법령 매핑표 및 업권법 갈음 특칙 근거서",
            "고영향 AI 2단계 판정서 및 영향평가서(ISO 42005)",
            "공정성·이해상충 결정 기록",
            "고객 사전고지·설명 제공·이의제기·보상 처리 이력",
        ],
    },
    KFairLayer.L2: {
        "layer": "L2",
        "name_ko": "거버넌스·인벤토리",
        "core_assertion": "책임·승인·독립성·변경관리와 전사 인벤토리가 실제로 작동한다.",
        "minimum_evidence": [
            "전사 AI 인벤토리(등급·재평가 트리거 포함) 및 RACI",
            "위원회 안건·반대의견·부결/조건부 승인 의결 기록",
            "내규 3단 체계, 임직원 교육 이력, 예외 승인(만료일 포함)",
            "형상·변경관리 대장",
        ],
    },
    KFairLayer.L3: {
        "layer": "L3",
        "name_ko": "모델 리스크·측정",
        "core_assertion": "데이터·모델·위험등급과 한계가 독립적으로 측정·검증·재평가되었다.",
        "minimum_evidence": [
            "데이터 계보(Lineage) 및 품질·편향 진단서",
            "모델 카드(Model Card) 및 독립 검증보고서",
            "성능·편향·드리프트(PSI 등) 상시 모니터링 지표",
            "위험평가 워크시트 및 1선·2선 캘리브레이션 기록",
        ],
    },
    KFairLayer.L4: {
        "layer": "L4",
        "name_ko": "자동화·설명가능성·보안",
        "core_assertion": "사람의 개입, 설명, 권한·보안 통제가 우회 없이 작동한다.",
        "minimum_evidence": [
            "HITL 검토 화면·검토 소요시간·반려·무검토 승인율 로그",
            "오버라이드 사유 기록 및 충실도 점검표",
            "고객 거절사유·설명 제공 이력(실제 기여요인 대조)",
            "에이전트 도구 호출 불변로그, 긴급정지(Kill-Switch)·레드티밍 결과",
        ],
    },
    KFairLayer.L5: {
        "layer": "L5",
        "name_ko": "시스템·제3자·금융안정",
        "core_assertion": "공급사슬·집중·복원력·보고 체계가 장애와 전이에 대비한다.",
        "minimum_evidence": [
            "제3자 등록부·하위 재위탁 사슬 및 AI/ML-BOM",
            "SLA·감사권·비학습·출구특약 계약서 및 운영 기준선 대사표",
            "백업 전환·BCP 도상훈련 결과 및 전환 후 검증기준",
            "AI 인시던트 보고·감독 정보공유 이력",
        ],
    },
}

AI_TYPE_CONTROL_TESTS: dict[AIType, dict[str, object]] = {
    AIType.PREDICTIVE: {
        "ai_type": AIType.PREDICTIVE.value,
        "name_ko": "판단형 AI (Predictive / Scoring)",
        "population_unit": "신청 · 거래 · 심사 결정 1건",
        "full_population_analytics": [
            "성능(AUC/KS)·오탐/미탐·승인율 분포 전수 계산",
            "보호집단·채널별 승인/거절 격차 및 대리변수 상관 분석",
            "입력 분포(PSI) 및 개념 드리프트 추이, 오버라이드율",
        ],
        "sampling_and_reperformance_focus": [
            "원시 데이터 스냅샷+코드+임계값으로 점수 및 승인/거절 결정 독립 재계산",
            "고객 제공 거절사유가 실제 SHAP 등 기여요인·정책과 일치하는지 대조",
            "고액·취약계층·거절 경계 구간 층화표본 집중 점검",
        ],
        "key_failure_paths": ["대리변수 간접 차별", "임계값 무단 변경", "거절사유 불일치", "드리프트 방치"],
    },
    AIType.GENERATIVE: {
        "ai_type": AIType.GENERATIVE.value,
        "name_ko": "생성형 AI (Generative / RAG / LLM)",
        "population_unit": "답변 · 생성 문서 · 대화 세션 1건",
        "full_population_analytics": [
            "사용량·오류율·고객 신고·금칙어 차단 분포",
            "근거문서(RAG) 참조 비율 및 인간 상담원 전환율",
            "개인정보·기밀 마스킹 필터 작동 로그",
        ],
        "sampling_and_reperformance_focus": [
            "모델 버전·프롬프트·RAG 인덱스·샘플링 조건 고정 후 반복 실행(산출 분포 검증)",
            "공식 기준문서 대조를 통한 사실성·근거성·완전성·정책 준수 평가",
            "폐지 약관·상충 문서·검색 실패·프롬프트 인젝션·탈옥 적대적 주입 시험",
        ],
        "key_failure_paths": ["환각 기반 오안내", "폐지 RAG 문서 인용", "간접 프롬프트 인젝션", "기밀·PII 유출"],
    },
    AIType.AGENTIC: {
        "ai_type": AIType.AGENTIC.value,
        "name_ko": "에이전트형 AI (Autonomous / Tool-Using Agent)",
        "population_unit": "목표 수신~종료까지의 실행 궤적(Trajectory) 1건",
        "full_population_analytics": [
            "도구 호출 빈도·권한 요청·중단·승인·실패복구 전수 분포",
            "비가역 행위(송금·주문·대외발신) 관문 통과율 및 한도 초과 시도",
            "불변로그 필수 필드(신원·위임·도구·인자·결과) 완전성",
        ],
        "sampling_and_reperformance_focus": [
            "도구 권한·네트워크 조건 재현 하에 호출 순서·범위 확장·복구 행동 재수행",
            "개별 권한이 아닌 '조회→판단→외부발신→송금' 권한 연쇄(Chaining) 우회 주입 시험",
            "권한 즉시 회수(Revocation) 및 Kill-Switch 작동 시간 실측",
        ],
        "key_failure_paths": ["권한 연쇄 우회", "과업 범위 무단 확장", "비가역 무승인 실행", "로그 단절"],
    },
    AIType.PHYSICAL: {
        "ai_type": AIType.PHYSICAL.value,
        "name_ko": "실세계 연계 AI (Physical AI / IoT / Sensor / Drone)",
        "population_unit": "센서 관측~금융결정(담보·공정률·충당금) 사건 1건",
        "full_population_analytics": [
            "센서 결측률·보정 이력·시간지연·장비별 편차 분포",
            "디지털 추정치 vs 현장 수동실사 결과 괴리율",
        ],
        "sampling_and_reperformance_focus": [
            "센서 교정 기록 확인 및 결측·지연·조작(Spoofing) 시나리오 주입",
            "현장 수동실사 대조를 통한 디지털-실물 괴리(담보가치·PF 공정률) 검증",
        ],
        "key_failure_paths": ["센서 오작동·조작", "디지털-실물 괴리", "담보·충당금 왜곡"],
    },
    AIType.THIRD_PARTY: {
        "ai_type": AIType.THIRD_PARTY.value,
        "name_ko": "제3자·외부 위탁 AI (SaaS / Foundation API)",
        "population_unit": "모델 버전 · 서비스 기간 · 변경/장애 사건 1건",
        "full_population_analytics": [
            "장애·지연·SLA 위반·버전 변경 이력 및 하위 수탁자 변경 현황",
            "로그 접근권·보존정책·데이터 비학습 설정 준수율",
        ],
        "sampling_and_reperformance_focus": [
            "계약·BOM·실제 운영 설정 3장부 재확인 및 무통보 변경 탐지 시험",
            "백업모형 전환훈련 재수행 및 전환 후 최소 업무기준 충족 검증",
            "SOC/ISO 인증서 외 자사 실제 유스케이스 설정의 독립 확인",
        ],
        "key_failure_paths": ["무통보 모델 변경", "미파악 하위 수탁자", "백업 전환 실패", "로그 접근 불가"],
    },
}


def get_layer_evidence_catalog() -> list[dict[str, object]]:
    """Return the 5-layer minimum audit evidence catalog."""
    return [LAYER_EVIDENCE_CATALOG[layer] for layer in KFairLayer]


def build_audit_plan(
    ai_type: AIType,
    risk_tier: RiskTier,
    population_size: int = 10000,
    tolerable_deviation_rate: float = 0.05,
    confidence_level: float = 0.95,
) -> dict[str, object]:
    """Generate an AI-type-specific operational assurance & 4-mode hybrid sampling plan."""
    playbook = AI_TYPE_CONTROL_TESTS[ai_type]

    # Attribute sampling statistical baseline: n = ceil(-ln(1 - confidence) / tolerable_rate)
    # adjusted for finite population and risk tier multiplier
    p = max(min(tolerable_deviation_rate, 0.5), 0.005)
    conf = max(min(confidence_level, 0.999), 0.80)
    raw_n = math.ceil(-math.log(1.0 - conf) / p)

    tier_factor = {
        RiskTier.LOW: 0.5,
        RiskTier.MEDIUM: 1.0,
        RiskTier.HIGH: 1.4,
        RiskTier.CRITICAL: 1.8,
    }[risk_tier]

    n_random = min(population_size, max(10, math.ceil(raw_n * tier_factor)))
    n_stratified = min(population_size, max(15, math.ceil(n_random * 0.6)))
    n_exception = min(population_size, max(10, math.ceil(n_random * 0.4)))
    n_adversarial = {
        RiskTier.LOW: 5,
        RiskTier.MEDIUM: 15,
        RiskTier.HIGH: 30,
        RiskTier.CRITICAL: 50,
    }[risk_tier]

    irreversible_note = (
        "주의: 고위험·초고위험 비가역 거래(무승인 송금·자동 제재 등)는 표본 추출 대신 100% 전수 로그 검증을 병행해야 합니다."
        if risk_tier in (RiskTier.HIGH, RiskTier.CRITICAL)
        else "전 모집단 자동 분석(이상 구간 식별) 수행 후 4종 혼합 표본으로 심층 검증하세요."
    )

    return {
        "ai_type": playbook["ai_type"],
        "name_ko": playbook["name_ko"],
        "risk_tier": risk_tier.value,
        "population_size": population_size,
        "population_unit": playbook["population_unit"],
        "full_population_analytics": playbook["full_population_analytics"],
        "sampling_and_reperformance_focus": playbook["sampling_and_reperformance_focus"],
        "key_failure_paths": playbook["key_failure_paths"],
        "hybrid_sampling_design": {
            "random_sample": {
                "count": n_random,
                "purpose": "전체 모집단에 대한 비편향 통계 추정",
            },
            "risk_stratified_sample": {
                "count": n_stratified,
                "purpose": "거절·고액·취약군·야간·저신뢰도·외부API 장애 구간 집중 점검",
            },
            "exception_judgment_sample": {
                "count": n_exception,
                "purpose": "오버라이드·민원·근접사고·정책 위반 희귀 사건 심층 검증",
            },
            "adversarial_test_cases": {
                "count": n_adversarial,
                "purpose": "프롬프트 인젝션·권한연쇄·센서조작·우회 시도 적대적 주입 시험",
            },
            "total_planned_cases": n_random + n_stratified + n_exception + n_adversarial,
            "irreversible_guidance": irreversible_note,
        },
        "minimum_event_log_schema": [
            "usecase_id",
            "model_and_prompt_policy_version",
            "input_data_hash_or_ref",
            "user_or_agent_identity",
            "output_and_confidence",
            "tool_calls_args_and_results",
            "human_review_approval_or_override_reason",
            "final_business_action_and_timestamp",
        ],
        "layer_evidence_checklist": get_layer_evidence_catalog(),
    }
