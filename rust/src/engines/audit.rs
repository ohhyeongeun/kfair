//! K-FAIR Chapter 13 Operational Assurance, Evidence Architecture & Audit Sampling Engine.

use serde::{Deserialize, Serialize};

use crate::models::{AIType, KFairLayer, RiskTier};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerEvidenceItem {
    pub layer: String,
    pub name_ko: String,
    pub core_assertion: String,
    pub minimum_evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleBucket {
    pub count: usize,
    pub purpose: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridSamplingDesign {
    pub random_sample: SampleBucket,
    pub risk_stratified_sample: SampleBucket,
    pub exception_judgment_sample: SampleBucket,
    pub adversarial_test_cases: SampleBucket,
    pub total_planned_cases: usize,
    pub irreversible_guidance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditPlan {
    pub ai_type: String,
    pub name_ko: String,
    pub risk_tier: String,
    pub population_size: usize,
    pub population_unit: String,
    pub full_population_analytics: Vec<String>,
    pub sampling_and_reperformance_focus: Vec<String>,
    pub key_failure_paths: Vec<String>,
    pub hybrid_sampling_design: HybridSamplingDesign,
    pub minimum_event_log_schema: Vec<String>,
    pub layer_evidence_checklist: Vec<LayerEvidenceItem>,
}

/// Return the 5-layer minimum audit evidence catalog.
pub fn get_layer_evidence_catalog() -> Vec<LayerEvidenceItem> {
    KFairLayer::ALL
        .into_iter()
        .map(|layer| match layer {
            KFairLayer::L1 => LayerEvidenceItem {
                layer: "L1".into(),
                name_ko: "가치·합법성".into(),
                core_assertion: "적용 법규·권리·이해상충·구제기준이 실제 의사결정에 반영되었다.".into(),
                minimum_evidence: vec![
                    "법령 매핑표 및 업권법 갈음 특칙 근거서".into(),
                    "고영향 AI 2단계 판정서 및 영향평가서(ISO 42005)".into(),
                    "공정성·이해상충 결정 기록".into(),
                    "고객 사전고지·설명 제공·이의제기·보상 처리 이력".into(),
                ],
            },
            KFairLayer::L2 => LayerEvidenceItem {
                layer: "L2".into(),
                name_ko: "거버넌스·인벤토리".into(),
                core_assertion: "책임·승인·독립성·변경관리와 전사 인벤토리가 실제로 작동한다.".into(),
                minimum_evidence: vec![
                    "전사 AI 인벤토리(등급·재평가 트리거 포함) 및 RACI".into(),
                    "위원회 안건·반대의견·부결/조건부 승인 의결 기록".into(),
                    "내규 3단 체계, 임직원 교육 이력, 예외 승인(만료일 포함)".into(),
                    "형상·변경관리 대장".into(),
                ],
            },
            KFairLayer::L3 => LayerEvidenceItem {
                layer: "L3".into(),
                name_ko: "모델 리스크·측정".into(),
                core_assertion: "데이터·모델·위험등급과 한계가 독립적으로 측정·검증·재평가되었다.".into(),
                minimum_evidence: vec![
                    "데이터 계보(Lineage) 및 품질·편향 진단서".into(),
                    "모델 카드(Model Card) 및 독립 검증보고서".into(),
                    "성능·편향·드리프트(PSI 등) 상시 모니터링 지표".into(),
                    "위험평가 워크시트 및 1선·2선 캘리브레이션 기록".into(),
                ],
            },
            KFairLayer::L4 => LayerEvidenceItem {
                layer: "L4".into(),
                name_ko: "자동화·설명가능성·보안".into(),
                core_assertion: "사람의 개입, 설명, 권한·보안 통제가 우회 없이 작동한다.".into(),
                minimum_evidence: vec![
                    "HITL 검토 화면·검토 소요시간·반려·무검토 승인율 로그".into(),
                    "오버라이드 사유 기록 및 충실도 점검표".into(),
                    "고객 거절사유·설명 제공 이력(실제 기여요인 대조)".into(),
                    "에이전트 도구 호출 불변로그, 긴급정지(Kill-Switch)·레드티밍 결과".into(),
                ],
            },
            KFairLayer::L5 => LayerEvidenceItem {
                layer: "L5".into(),
                name_ko: "시스템·제3자·금융안정".into(),
                core_assertion: "공급사슬·집중·복원력·보고 체계가 장애와 전이에 대비한다.".into(),
                minimum_evidence: vec![
                    "제3자 등록부·하위 재위탁 사슬 및 AI/ML-BOM".into(),
                    "SLA·감사권·비학습·출구특약 계약서 및 운영 기준선 대사표".into(),
                    "백업 전환·BCP 도상훈련 결과 및 전환 후 검증기준".into(),
                    "AI 인시던트 보고·감독 정보공유 이력".into(),
                ],
            },
        })
        .collect()
}

struct PlaybookSpec {
    name_ko: &'static str,
    population_unit: &'static str,
    full_population_analytics: &'static [&'static str],
    sampling_and_reperformance_focus: &'static [&'static str],
    key_failure_paths: &'static [&'static str],
}

fn ai_type_playbook(ai_type: AIType) -> PlaybookSpec {
    match ai_type {
        AIType::Predictive => PlaybookSpec {
            name_ko: "판단형 AI (Predictive / Scoring)",
            population_unit: "신청 · 거래 · 심사 결정 1건",
            full_population_analytics: &[
                "성능(AUC/KS)·오탐/미탐·승인율 분포 전수 계산",
                "보호집단·채널별 승인/거절 격차 및 대리변수 상관 분석",
                "입력 분포(PSI) 및 개념 드리프트 추이, 오버라이드율",
            ],
            sampling_and_reperformance_focus: &[
                "원시 데이터 스냅샷+코드+임계값으로 점수 및 승인/거절 결정 독립 재계산",
                "고객 제공 거절사유가 실제 SHAP 등 기여요인·정책과 일치하는지 대조",
                "고액·취약계층·거절 경계 구간 층화표본 집중 점검",
            ],
            key_failure_paths: &[
                "대리변수 간접 차별",
                "임계값 무단 변경",
                "거절사유 불일치",
                "드리프트 방치",
            ],
        },
        AIType::Generative => PlaybookSpec {
            name_ko: "생성형 AI (Generative / RAG / LLM)",
            population_unit: "답변 · 생성 문서 · 대화 세션 1건",
            full_population_analytics: &[
                "사용량·오류율·고객 신고·금칙어 차단 분포",
                "근거문서(RAG) 참조 비율 및 인간 상담원 전환율",
                "개인정보·기밀 마스킹 필터 작동 로그",
            ],
            sampling_and_reperformance_focus: &[
                "모델 버전·프롬프트·RAG 인덱스·샘플링 조건 고정 후 반복 실행(산출 분포 검증)",
                "공식 기준문서 대조를 통한 사실성·근거성·완전성·정책 준수 평가",
                "폐지 약관·상충 문서·검색 실패·프롬프트 인젝션·탈옥 적대적 주입 시험",
            ],
            key_failure_paths: &[
                "환각 기반 오안내",
                "폐지 RAG 문서 인용",
                "간접 프롬프트 인젝션",
                "기밀·PII 유출",
            ],
        },
        AIType::Agentic => PlaybookSpec {
            name_ko: "에이전트형 AI (Autonomous / Tool-Using Agent)",
            population_unit: "목표 수신~종료까지의 실행 궤적(Trajectory) 1건",
            full_population_analytics: &[
                "도구 호출 빈도·권한 요청·중단·승인·실패복구 전수 분포",
                "비가역 행위(송금·주문·대외발신) 관문 통과율 및 한도 초과 시도",
                "불변로그 필수 필드(신원·위임·도구·인자·결과) 완전성",
            ],
            sampling_and_reperformance_focus: &[
                "도구 권한·네트워크 조건 재현 하에 호출 순서·범위 확장·복구 행동 재수행",
                "개별 권한이 아닌 '조회→판단→외부발신→송금' 권한 연쇄(Chaining) 우회 주입 시험",
                "권한 즉시 회수(Revocation) 및 Kill-Switch 작동 시간 실측",
            ],
            key_failure_paths: &[
                "권한 연쇄 우회",
                "과업 범위 무단 확장",
                "비가역 무승인 실행",
                "로그 단절",
            ],
        },
        AIType::Physical => PlaybookSpec {
            name_ko: "실세계 연계 AI (Physical AI / IoT / Sensor / Drone)",
            population_unit: "센서 관측~금융결정(담보·공정률·충당금) 사건 1건",
            full_population_analytics: &[
                "센서 결측률·보정 이력·시간지연·장비별 편차 분포",
                "디지털 추정치 vs 현장 수동실사 결과 괴리율",
            ],
            sampling_and_reperformance_focus: &[
                "센서 교정 기록 확인 및 결측·지연·조작(Spoofing) 시나리오 주입",
                "현장 수동실사 대조를 통한 디지털-실물 괴리(담보가치·PF 공정률) 검증",
            ],
            key_failure_paths: &["센서 오작동·조작", "디지털-실물 괴리", "담보·충당금 왜곡"],
        },
        AIType::ThirdParty => PlaybookSpec {
            name_ko: "제3자·외부 위탁 AI (SaaS / Foundation API)",
            population_unit: "모델 버전 · 서비스 기간 · 변경/장애 사건 1건",
            full_population_analytics: &[
                "장애·지연·SLA 위반·버전 변경 이력 및 하위 수탁자 변경 현황",
                "로그 접근권·보존정책·데이터 비학습 설정 준수율",
            ],
            sampling_and_reperformance_focus: &[
                "계약·BOM·실제 운영 설정 3장부 재확인 및 무통보 변경 탐지 시험",
                "백업모형 전환훈련 재수행 및 전환 후 최소 업무기준 충족 검증",
                "SOC/ISO 인증서 외 자사 실제 유스케이스 설정의 독립 확인",
            ],
            key_failure_paths: &[
                "무통보 모델 변경",
                "미파악 하위 수탁자",
                "백업 전환 실패",
                "로그 접근 불가",
            ],
        },
    }
}

/// Generate an AI-type-specific operational assurance & 4-mode hybrid sampling plan.
pub fn build_audit_plan(
    ai_type: AIType,
    risk_tier: RiskTier,
    population_size: usize,
    tolerable_deviation_rate: f64,
    confidence_level: f64,
) -> AuditPlan {
    let playbook = ai_type_playbook(ai_type);

    let p = tolerable_deviation_rate.clamp(0.005, 0.5);
    let conf = confidence_level.clamp(0.80, 0.999);
    let raw_n = (-(1.0 - conf).ln() / p).ceil() as usize;

    let tier_factor = match risk_tier {
        RiskTier::Low => 0.5,
        RiskTier::Medium => 1.0,
        RiskTier::High => 1.4,
        RiskTier::Critical => 1.8,
    };

    let n_random = ((raw_n as f64 * tier_factor).ceil() as usize)
        .max(10)
        .min(population_size);
    let n_stratified = ((n_random as f64 * 0.6).ceil() as usize)
        .max(15)
        .min(population_size);
    let n_exception = ((n_random as f64 * 0.4).ceil() as usize)
        .max(10)
        .min(population_size);
    let n_adversarial = match risk_tier {
        RiskTier::Low => 5,
        RiskTier::Medium => 15,
        RiskTier::High => 30,
        RiskTier::Critical => 50,
    };

    let irreversible_guidance = if matches!(risk_tier, RiskTier::High | RiskTier::Critical) {
        "주의: 고위험·초고위험 비가역 거래(무승인 송금·자동 제재 등)는 표본 추출 대신 100% 전수 로그 검증을 병행해야 합니다.".to_string()
    } else {
        "전 모집단 자동 분석(이상 구간 식별) 수행 후 4종 혼합 표본으로 심층 검증하세요."
            .to_string()
    };

    AuditPlan {
        ai_type: ai_type.as_str().to_string(),
        name_ko: playbook.name_ko.to_string(),
        risk_tier: risk_tier.as_str().to_string(),
        population_size,
        population_unit: playbook.population_unit.to_string(),
        full_population_analytics: playbook
            .full_population_analytics
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        sampling_and_reperformance_focus: playbook
            .sampling_and_reperformance_focus
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        key_failure_paths: playbook
            .key_failure_paths
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        hybrid_sampling_design: HybridSamplingDesign {
            random_sample: SampleBucket {
                count: n_random,
                purpose: "전체 모집단에 대한 비편향 통계 추정".into(),
            },
            risk_stratified_sample: SampleBucket {
                count: n_stratified,
                purpose: "거절·고액·취약군·야간·저신뢰도·외부API 장애 구간 집중 점검".into(),
            },
            exception_judgment_sample: SampleBucket {
                count: n_exception,
                purpose: "오버라이드·민원·근접사고·정책 위반 희귀 사건 심층 검증".into(),
            },
            adversarial_test_cases: SampleBucket {
                count: n_adversarial,
                purpose: "프롬프트 인젝션·권한연쇄·센서조작·우회 시도 적대적 주입 시험".into(),
            },
            total_planned_cases: n_random + n_stratified + n_exception + n_adversarial,
            irreversible_guidance,
        },
        minimum_event_log_schema: vec![
            "usecase_id".into(),
            "model_and_prompt_policy_version".into(),
            "input_data_hash_or_ref".into(),
            "user_or_agent_identity".into(),
            "output_and_confidence".into(),
            "tool_calls_args_and_results".into(),
            "human_review_approval_or_override_reason".into(),
            "final_business_action_and_timestamp".into(),
        ],
        layer_evidence_checklist: get_layer_evidence_catalog(),
    }
}
