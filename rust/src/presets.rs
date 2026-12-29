//! Built-in realistic sample presets for instant exploration and CLI demos.

use chrono::NaiveDate;

use crate::engines::matrix::build_default_matrix;
use crate::engines::scoring::default_items_for_sector;
use crate::models::{
    AIServiceProfile, AIType, BOMComponent, CellStatus, FinancialSector, HighImpactInput,
    KFairLayer, LifecycleStage, MatrixCellInput, MaturityInput, MaturityLayerInput,
    OperationalBaselineEntry, ReassessmentTriggersInput, RecognitionLevel, RiskAssessmentInput,
    RiskItemAssessment, StabilityTriggersInput, SupplyChainInput, ThirdPartyEntry,
};

pub const PRESET_NAMES: &[&str] = &["bank_credit", "insurance_genai", "trading_agent"];

pub fn get_preset_assessment(name: &str) -> Option<RiskAssessmentInput> {
    match name {
        "bank_credit" => Some(preset_bank_credit_scoring()),
        "insurance_genai" => Some(preset_insurance_genai_chatbot()),
        "trading_agent" => Some(preset_autonomous_trading_agent()),
        _ => None,
    }
}

pub fn all_preset_assessments() -> Vec<RiskAssessmentInput> {
    vec![
        preset_bank_credit_scoring(),
        preset_insurance_genai_chatbot(),
        preset_autonomous_trading_agent(),
    ]
}

/// High-Impact Bank Credit Scoring AI (은행 신용평가 AI).
pub fn preset_bank_credit_scoring() -> RiskAssessmentInput {
    let mut items = default_items_for_sector(Some(FinancialSector::Banking), 0.8, 0.45);
    let overrides: [(&str, f64, f64, &str); 8] = [
        ("LEG-1", 0.9, 0.5, "금소법 적합성·설명의무 점검표 v2.1"),
        ("LEG-2", 1.0, 0.4, "고영향 AI 2단계 판정서 초안"),
        ("LEG-3", 0.9, 0.6, "신용정보법 제36조의2 대응권 절차서"),
        ("REL-2", 0.85, 0.3, "대리변수 상관 분석 진행 중"),
        ("REL-3", 0.85, 0.3, "집단별 승인율 격차 리포트"),
        ("REL-4", 0.8, 0.5, "SHAP 기반 거절사유 코드 매핑표"),
        ("SEC-2", 0.7, 0.6, "이중화 및 수동심사 전환 절차"),
        ("SEC-3", 0.6, 0.3, "외부 CB 데이터 위탁계약서"),
    ];

    for it in &mut items {
        if let Some((_, exp, mit, ev)) = overrides.iter().find(|(id, _, _, _)| *id == it.item_id) {
            it.exposure_ratio = *exp;
            it.mitigation_rate = *mit;
            it.evidence_ref = (*ev).to_string();
        }
    }

    RiskAssessmentInput {
        service: AIServiceProfile {
            usecase_id: "AI-BNK-001".into(),
            name: "개인신용대출 AI 자동심사·신용평가 시스템".into(),
            sector: FinancialSector::Banking,
            ai_type: AIType::Predictive,
            owner_department: "리테일여신본부".into(),
            description: "비금융 대안정보 및 내부 거래 데이터를 결합하여 신용등급 및 대출 한도를 산출하는 핵심 심사 AI".into(),
            weight_override_approved_by: None,
        },
        items,
        high_impact: HighImpactInput {
            customer_facing: true,
            developed_in_house_or_commissioned: true,
            large_scale_training_or_arch_change: false,
            major_functional_modification: false,
            in_statutory_domain: true,
            ai_dependency_high: true,
            uses_sensitive_or_proxy_data: true,
            broad_impact_or_high_frequency: true,
            covered_by_credit_info_act: true,
            covered_by_fcp_act: true,
        },
        stability_triggers: StabilityTriggersInput {
            critical_function_linked: true,
            shared_foundation_or_cloud: false,
            ..Default::default()
        },
        reassessment_triggers: ReassessmentTriggersInput {
            new_data_sources_added: true,
            last_assessed_date: NaiveDate::from_ymd_opt(2025, 11, 1),
            ..Default::default()
        },
    }
}

/// Insurance Claims GenAI Chatbot (보험금 청구 안내 생성형 AI 챗봇).
pub fn preset_insurance_genai_chatbot() -> RiskAssessmentInput {
    let mut items = default_items_for_sector(Some(FinancialSector::Insurance), 0.75, 0.35);
    for it in &mut items {
        match it.item_id.as_str() {
            "SEC-1" | "SEC-3" | "SEC-4" => {
                it.exposure_ratio = 0.9;
                it.mitigation_rate = 0.2;
                it.recognition_level = Some(RecognitionLevel::Documented);
                it.evidence_ref = "보안 정책 초안 (레드티밍 미완료)".into();
            }
            "REL-1" | "REL-4" => {
                it.exposure_ratio = 0.85;
                it.mitigation_rate = 0.3;
                it.evidence_ref = "RAG 약관 검증 샘플링 절차서".into();
            }
            _ => {
                it.evidence_ref = "기본 내부통제 점검표".into();
            }
        }
    }

    RiskAssessmentInput {
        service: AIServiceProfile {
            usecase_id: "AI-INS-004".into(),
            name: "보험금 청구 절차 안내 생성형 AI 챗봇 (RAG)".into(),
            sector: FinancialSector::Insurance,
            ai_type: AIType::Generative,
            owner_department: "디지털보상혁신팀".into(),
            description: "보험 약관 및 청구 가이드를 RAG로 참조해 고객에게 청구 절차와 필요 서류를 안내하는 생성형 AI".into(),
            weight_override_approved_by: None,
        },
        items,
        high_impact: HighImpactInput {
            customer_facing: true,
            developed_in_house_or_commissioned: false,
            large_scale_training_or_arch_change: false,
            major_functional_modification: false,
            in_statutory_domain: false,
            ai_dependency_high: false,
            uses_sensitive_or_proxy_data: true,
            broad_impact_or_high_frequency: true,
            covered_by_credit_info_act: false,
            covered_by_fcp_act: true,
        },
        stability_triggers: StabilityTriggersInput {
            shared_foundation_or_cloud: true,
            cascading_attack_or_error: false,
            ..Default::default()
        },
        reassessment_triggers: ReassessmentTriggersInput {
            vendor_base_model_changed: true,
            ..Default::default()
        },
    }
}

/// Autonomous Wealth/Trading Agent (증권·자산운용 자율 AI 에이전트 — CRITICAL).
pub fn preset_autonomous_trading_agent() -> RiskAssessmentInput {
    let mut items = default_items_for_sector(Some(FinancialSector::Securities), 0.9, 0.2);
    for it in &mut items {
        it.evidence_ref = "초기 아키텍처 설계서".into();
    }

    RiskAssessmentInput {
        service: AIServiceProfile {
            usecase_id: "AI-SEC-009".into(),
            name: "자율 포트폴리오 리밸런싱·주문 실행 AI 에이전트".into(),
            sector: FinancialSector::Securities,
            ai_type: AIType::Agentic,
            owner_department: "퀀트트레이딩본부".into(),
            description: "시장 뉴스·공시·호가를 실시간 분석하고 외부 API 도구를 호출해 리밸런싱 주문을 실행하는 AI 에이전트".into(),
            weight_override_approved_by: Some("AI위험관리위원회-2026-04호".into()),
        },
        items,
        high_impact: HighImpactInput {
            customer_facing: true,
            developed_in_house_or_commissioned: true,
            large_scale_training_or_arch_change: false,
            major_functional_modification: true,
            in_statutory_domain: true,
            ai_dependency_high: true,
            uses_sensitive_or_proxy_data: false,
            broad_impact_or_high_frequency: true,
            covered_by_credit_info_act: false,
            covered_by_fcp_act: true,
        },
        stability_triggers: StabilityTriggersInput {
            critical_function_linked: true,
            shared_foundation_or_cloud: true,
            market_herding_or_correlation: true,
            irreversible_high_speed: true,
            low_substitutability: false,
            cascading_attack_or_error: true,
        },
        reassessment_triggers: ReassessmentTriggersInput::default(),
    }
}

/// Sample 1st-line vs 2nd-line calibration discrepancy (Card Limit Increase AI).
pub fn preset_calibration_pair() -> (String, Vec<RiskItemAssessment>, Vec<RiskItemAssessment>) {
    let mut first_line = default_items_for_sector(Some(FinancialSector::CardCredit), 0.6, 0.5);
    let mut second_line = default_items_for_sector(Some(FinancialSector::CardCredit), 0.8, 0.25);

    for it in &mut first_line {
        if it.item_id == "LEG-3" {
            it.exposure_ratio = 0.2;
            it.mitigation_rate = 0.8;
        }
        if it.item_id == "REL-2" {
            it.mitigation_rate = 0.8;
        }
    }
    for it in &mut second_line {
        if it.item_id == "LEG-3" {
            it.exposure_ratio = 1.0;
            it.mitigation_rate = 0.2;
        }
        if it.item_id == "REL-2" {
            it.mitigation_rate = 0.2;
        }
    }

    ("AI-CRD-002".to_string(), first_line, second_line)
}

/// 3-weeks-before-launch scenario with missing cells (conditional approval demo).
pub fn preset_matrix_conditional_launch() -> (String, Vec<MatrixCellInput>) {
    use KFairLayer::*;
    use LifecycleStage::*;

    let mut cells = build_default_matrix(CellStatus::Ready);
    let missing_coords = [
        (L5, S1Planning),
        (L4, S4Implementation),
        (L1, S4Implementation),
        (L5, S5Operation),
        (L4, S5Operation),
        (L1, S6Retirement),
        (L2, S6Retirement),
        (L3, S6Retirement),
        (L4, S6Retirement),
        (L5, S6Retirement),
    ];

    for c in &mut cells {
        if missing_coords.contains(&(c.layer, c.stage)) {
            c.status = CellStatus::Missing;
            c.evidence.clear();
        } else if (c.layer, c.stage) == (L3, S3Development) {
            c.status = CellStatus::Partial;
            c.is_inferred = true;
        }
    }

    ("AI-INS-004".to_string(), cells)
}

/// Multi-usecase financial AI supply chain illustrating hidden common-cause concentration & drift.
pub fn preset_supply_chain_drill() -> SupplyChainInput {
    SupplyChainInput {
        third_party_registry: vec![
            ThirdPartyEntry {
                usecase_id: "AI-BNK-CS".into(),
                component_id: "COMP-CS-SAAS".into(),
                vendor_name: "FinChat SaaS Inc.".into(),
                service_name: "AI 고객상담 플랫폼".into(),
                criticality: "HIGH".into(),
                data_region: "ap-northeast-2".into(),
                subprocessors_known: false,
                subprocessors: vec![],
                audit_right_in_contract: true,
                exit_clause_defined: false,
            },
            ThirdPartyEntry {
                usecase_id: "AI-BNK-AML".into(),
                component_id: "COMP-AML-LLM".into(),
                vendor_name: "GlobalCloud AI".into(),
                service_name: "AML 조사 초안 LLM API".into(),
                criticality: "CRITICAL".into(),
                data_region: "ap-northeast-2".into(),
                subprocessors_known: true,
                subprocessors: vec!["Cloud-US-East".into(), "VectorHost-KR".into()],
                audit_right_in_contract: true,
                exit_clause_defined: true,
            },
        ],
        bom_components: vec![
            BOMComponent {
                usecase_id: "AI-BNK-CS".into(),
                component_id: "COMP-CS-SAAS".into(),
                component_type: "foundation_model".into(),
                provider: "GlobalCloud AI".into(),
                model_family: "Frontier-LLM-4".into(),
                exact_version: "frontier-4-latest".into(),
                uses_mutable_alias: true,
                cloud_region: "ap-northeast-2".into(),
                control_plane_id: "globalcloud-kr-ctrl-01".into(),
                data_lineage_documented: true,
                fallback_component_id: Some("COMP-CS-BACKUP".into()),
                fallback_drilled_recently: false,
                fallback_verification_criteria_defined: false,
            },
            BOMComponent {
                usecase_id: "AI-BNK-AML".into(),
                component_id: "COMP-AML-LLM".into(),
                component_type: "foundation_model".into(),
                provider: "GlobalCloud AI".into(),
                model_family: "Frontier-LLM-4".into(),
                exact_version: "frontier-4-2026-05-01".into(),
                uses_mutable_alias: false,
                cloud_region: "ap-northeast-2".into(),
                control_plane_id: "globalcloud-kr-ctrl-01".into(),
                data_lineage_documented: true,
                fallback_component_id: None,
                fallback_drilled_recently: false,
                fallback_verification_criteria_defined: false,
            },
            BOMComponent {
                usecase_id: "AI-BNK-COMP".into(),
                component_id: "COMP-MINWON-LLM".into(),
                component_type: "foundation_model".into(),
                provider: "GlobalCloud AI".into(),
                model_family: "Frontier-LLM-4".into(),
                exact_version: "frontier-4-2026-05-01".into(),
                uses_mutable_alias: false,
                cloud_region: "ap-northeast-2".into(),
                control_plane_id: "globalcloud-kr-ctrl-01".into(),
                data_lineage_documented: true,
                fallback_component_id: Some("COMP-MINWON-MANUAL".into()),
                fallback_drilled_recently: true,
                fallback_verification_criteria_defined: true,
            },
        ],
        operational_baselines: vec![
            OperationalBaselineEntry {
                usecase_id: "AI-BNK-CS".into(),
                component_id: "COMP-CS-SAAS".into(),
                active_version: "frontier-4-latest".into(),
                prompt_policy_version: "v1.0".into(),
                rag_index_version: "v1.0".into(),
                immutable_log_enabled: true,
                required_log_fields_pct: 78.0,
            },
            OperationalBaselineEntry {
                usecase_id: "AI-BNK-AML".into(),
                component_id: "COMP-AML-LLM".into(),
                active_version: "frontier-4-2026-08-15".into(),
                prompt_policy_version: "v1.0".into(),
                rag_index_version: "v1.0".into(),
                immutable_log_enabled: true,
                required_log_fields_pct: 92.0,
            },
            OperationalBaselineEntry {
                usecase_id: "AI-BNK-SUM".into(),
                component_id: "COMP-SHADOW-EMBED".into(),
                active_version: "embed-v3".into(),
                prompt_policy_version: "v1.0".into(),
                rag_index_version: "v1.0".into(),
                immutable_log_enabled: true,
                required_log_fields_pct: 45.0,
            },
        ],
    }
}

/// Financial Group maturity sample demonstrating Weakest-Link (L5=Level 1) & evidence debt.
pub fn preset_maturity_sample() -> MaturityInput {
    MaturityInput {
        organization_name: "K-Finance Holding Group".into(),
        include_agentic_extension: true,
        layers: vec![
            MaturityLayerInput {
                layer: KFairLayer::L1,
                claimed_level: 3,
                evidences: vec![
                    "인공지능기본법·금소법 법령 매핑표".into(),
                    "고영향 AI 2단계 판정 실적 12건".into(),
                ],
            },
            MaturityLayerInput {
                layer: KFairLayer::L2,
                claimed_level: 3,
                evidences: vec![
                    "AI 위험관리 내규 3단 체계".into(),
                    "AI 윤리위원회 조건부 승인·부결 의결서 4건".into(),
                ],
            },
            MaturityLayerInput {
                layer: KFairLayer::L3,
                claimed_level: 4,
                evidences: vec![
                    "전 서비스 100점 정량 위험평가 완료".into(),
                    "1선·2선 캘리브레이션 세션 2회 기록".into(),
                    "PSI/드리프트 상시 모니터링 리포트".into(),
                ],
            },
            MaturityLayerInput {
                layer: KFairLayer::L4,
                claimed_level: 3,
                evidences: vec!["HITL 화면 설계서".into()],
            },
            MaturityLayerInput {
                layer: KFairLayer::L5,
                claimed_level: 1,
                evidences: vec![],
            },
        ],
    }
}
