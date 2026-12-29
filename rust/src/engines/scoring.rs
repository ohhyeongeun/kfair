//! K-FAIR L3 Quantitative Risk Scoring, Residual Risk, Tiering & 2-Line Calibration Engine.

use std::collections::{BTreeMap, HashMap};

use chrono::{Local, NaiveDate};
use rayon::prelude::*;

use crate::engines::high_impact::evaluate_high_impact;
use crate::models::{
    round_dp, ActiveStabilityTrigger, CalibrationItemComparison, FinancialSector,
    ItemAssessmentOutput, PrincipleBreakdown, PrincipleKey, RiskAssessmentInput,
    RiskAssessmentResult, RiskItemAssessment, RiskTier, StabilityTriggersInput,
    ValidationGapReport,
};

struct DefaultItemSpec {
    item_id: &'static str,
    principle: PrincipleKey,
    name_ko: &'static str,
    name_en: &'static str,
    max_weight: f64,
}

const DEFAULT_RISK_ITEMS: &[DefaultItemSpec] = &[
    // 1. 합법성 (Legality: 20 pts)
    DefaultItemSpec {
        item_id: "LEG-1",
        principle: PrincipleKey::Legality,
        name_ko: "금융소비자보호법 위반 가능성",
        name_en: "Financial Consumer Protection Act Exposure",
        max_weight: 8.0,
    },
    DefaultItemSpec {
        item_id: "LEG-2",
        principle: PrincipleKey::Legality,
        name_ko: "인공지능기본법 준수 위험",
        name_en: "Korea AI Basic Act Compliance Risk",
        max_weight: 4.0,
    },
    DefaultItemSpec {
        item_id: "LEG-3",
        principle: PrincipleKey::Legality,
        name_ko: "데이터 관련법(신용정보법·개보법)",
        name_en: "Data & Credit Information Law Exposure",
        max_weight: 4.0,
    },
    DefaultItemSpec {
        item_id: "LEG-4",
        principle: PrincipleKey::Legality,
        name_ko: "개별 업권법 위반 가능성",
        name_en: "Sector-Specific Statutory Exposure",
        max_weight: 4.0,
    },
    // 2. 신뢰성 (Reliability: 30 pts)
    DefaultItemSpec {
        item_id: "REL-1",
        principle: PrincipleKey::Reliability,
        name_ko: "데이터·산출 품질 위험",
        name_en: "Data & Output Quality",
        max_weight: 6.0,
    },
    DefaultItemSpec {
        item_id: "REL-2",
        principle: PrincipleKey::Reliability,
        name_ko: "편향성(Bias) 위험",
        name_en: "Algorithmic & Data Bias",
        max_weight: 6.0,
    },
    DefaultItemSpec {
        item_id: "REL-3",
        principle: PrincipleKey::Reliability,
        name_ko: "공정성(Fairness) 위험",
        name_en: "Outcome Fairness & Proxy Discrimination",
        max_weight: 6.0,
    },
    DefaultItemSpec {
        item_id: "REL-4",
        principle: PrincipleKey::Reliability,
        name_ko: "설명가능성(Explainability) 부족",
        name_en: "Explainability & Reason-Code Adequacy",
        max_weight: 6.0,
    },
    DefaultItemSpec {
        item_id: "REL-5",
        principle: PrincipleKey::Reliability,
        name_ko: "모델 성능·드리프트 위험",
        name_en: "Model Performance & Drift Risk",
        max_weight: 6.0,
    },
    // 3. 신의성실 (Good Faith: 20 pts)
    DefaultItemSpec {
        item_id: "GDF-1",
        principle: PrincipleKey::GoodFaith,
        name_ko: "계약·권리 침해 가능성",
        name_en: "Contractual & Legal Rights Impact",
        max_weight: 6.0,
    },
    DefaultItemSpec {
        item_id: "GDF-2",
        principle: PrincipleKey::GoodFaith,
        name_ko: "책임 투명성 및 이해상충",
        name_en: "Accountability Transparency & Conflict of Interest",
        max_weight: 6.0,
    },
    DefaultItemSpec {
        item_id: "GDF-3",
        principle: PrincipleKey::GoodFaith,
        name_ko: "소비자 보호·구제 방안 미흡",
        name_en: "Consumer Protection & Redress Gaps",
        max_weight: 8.0,
    },
    // 4. 보안성 (Security: 30 pts)
    DefaultItemSpec {
        item_id: "SEC-1",
        principle: PrincipleKey::Security,
        name_ko: "AI 보안·공격 취약성",
        name_en: "AI Security & Adversarial Robustness",
        max_weight: 8.0,
    },
    DefaultItemSpec {
        item_id: "SEC-2",
        principle: PrincipleKey::Security,
        name_ko: "시스템 안정성·운영복원력",
        name_en: "Operational Stability & Resilience",
        max_weight: 8.0,
    },
    DefaultItemSpec {
        item_id: "SEC-3",
        principle: PrincipleKey::Security,
        name_ko: "제3자·위탁관리 위험",
        name_en: "Third-Party & Outsourcing Risk",
        max_weight: 8.0,
    },
    DefaultItemSpec {
        item_id: "SEC-4",
        principle: PrincipleKey::Security,
        name_ko: "개인정보·프라이버시 유출 위험",
        name_en: "Privacy & Data Leakage Risk",
        max_weight: 6.0,
    },
];

fn sector_weight_adjustment(sector: FinancialSector, item_id: &str) -> Option<f64> {
    match (sector, item_id) {
        (FinancialSector::VirtualAsset, "LEG-1") => Some(4.0),
        (FinancialSector::VirtualAsset, "LEG-4") => Some(8.0),
        (FinancialSector::VirtualAsset, "SEC-1") => Some(10.0),
        (FinancialSector::VirtualAsset, "GDF-1") => Some(4.0),

        (FinancialSector::Securities, "SEC-2") => Some(10.0),
        (FinancialSector::Securities, "REL-5") => Some(8.0),
        (FinancialSector::Securities, "GDF-3") => Some(6.0),
        (FinancialSector::Securities, "LEG-1") => Some(6.0),

        (FinancialSector::Fmi, "SEC-2") => Some(12.0),
        (FinancialSector::Fmi, "SEC-3") => Some(10.0),
        (FinancialSector::Fmi, "GDF-3") => Some(4.0),
        (FinancialSector::Fmi, "LEG-1") => Some(6.0),

        (FinancialSector::SuptechRegulator, "LEG-2") => Some(6.0),
        (FinancialSector::SuptechRegulator, "REL-4") => Some(8.0),
        (FinancialSector::SuptechRegulator, "GDF-1") => Some(8.0),
        (FinancialSector::SuptechRegulator, "LEG-1") => Some(4.0),
        (FinancialSector::SuptechRegulator, "SEC-3") => Some(6.0),
        _ => None,
    }
}

pub fn tier_controls(tier: RiskTier) -> Vec<String> {
    match tier {
        RiskTier::Low => vec![
            "[공통 기본] 출시 전 경감조치 확인 및 기본 검증",
            "[공통 기본] 인벤토리 등재 및 운영 모니터링·정기 보고",
            "[완화 적용] 승인 절차 간소화 및 문서화 범위 축소 (통제 면제 불가)",
        ],
        RiskTier::Medium => vec![
            "[기본 통제] 내규 기반 위험관리·독립 검증 수행",
            "[기본 통제] 성능·편향·드리프트 정기 모니터링 및 임계치 관리",
            "[기본 통제] 전담조직 적정성 검토 및 12개월 주기 재평가",
        ],
        RiskTier::High => vec![
            "[강화 통제] AI 윤리위원회(또는 위험관리위원회) 사전 승인 필수",
            "[강화 통제] 독립 제2선 또는 외부 전문/인증기관 사후·독립 검증",
            "[강화 통제] 실질적 인간 개입(HITL), 오버라이드 사유 기록 및 긴급정지(Kill-Switch) 필수",
            "[강화 통제] 고빈도 모니터링, 레드티밍 및 백업모형 전환훈련 수행",
            "[강화 통제] AI/ML-BOM 등록 및 상세 설명·고객 이의제기 절차 구비",
        ],
        RiskTier::Critical => vec![
            "[최고 통제] 위원회 심의를 통한 상품·서비스 출시 여부 자체 재검토 (Go / No-Go)",
            "[최고 통제] 고위험(HIGH) 전체 통제 + 노출 한도·단계적 출시(Canary/Shadow) 의무화",
            "[최고 통제] 이사회 보고 및 감독당국 사전 협의·정보공유 검토",
            "[최고 통제] 전면 수동 복귀 경로 및 최소 서비스 모드(BCP) 검증 완료 전 출시 보류",
        ],
    }
    .into_iter()
    .map(String::from)
    .collect()
}

/// Build the 16-item risk assessment template with optional sector exposure weights.
pub fn default_items_for_sector(
    sector: Option<FinancialSector>,
    exposure_ratio: f64,
    mitigation_rate: f64,
) -> Vec<RiskItemAssessment> {
    DEFAULT_RISK_ITEMS
        .iter()
        .map(|raw| {
            let weight = sector
                .and_then(|s| sector_weight_adjustment(s, raw.item_id))
                .unwrap_or(raw.max_weight);
            RiskItemAssessment {
                item_id: raw.item_id.to_string(),
                principle: raw.principle,
                name_ko: raw.name_ko.to_string(),
                name_en: raw.name_en.to_string(),
                max_weight: weight,
                exposure_ratio,
                mitigation_rate,
                recognition_level: None,
                mitigation_plan: String::new(),
                evidence_ref: String::new(),
                judgment_note: String::new(),
            }
        })
        .collect()
}

/// Apply K-FAIR 25 / 50 / 75 threshold cutoffs.
pub fn score_to_tier(residual_score: f64) -> RiskTier {
    if residual_score < 25.0 {
        RiskTier::Low
    } else if residual_score < 50.0 {
        RiskTier::Medium
    } else if residual_score < 75.0 {
        RiskTier::High
    } else {
        RiskTier::Critical
    }
}

/// Return all triggered L5 financial stability qualitative veto items.
pub fn evaluate_stability_triggers(
    triggers: &StabilityTriggersInput,
) -> Vec<ActiveStabilityTrigger> {
    let checks: [(&str, bool, &str, &str); 6] = [
        (
            "critical_function_linked",
            triggers.critical_function_linked,
            "중요 기능 연계 (Critical Function)",
            "출시위원회 상향 심의, 수동·대체 경로(Manual/Fallback) 사전 확보",
        ),
        (
            "shared_foundation_or_cloud",
            triggers.shared_foundation_or_cloud,
            "공유 의존·집중 (Shared Dependency)",
            "공급자·모델 다변화, 노출 한도 설정, 감독당국 집중 정보 공유",
        ),
        (
            "market_herding_or_correlation",
            triggers.market_herding_or_correlation,
            "시장 동조화·수렴 (Market Herding)",
            "속도·규모 한도, 서킷브레이커(Circuit Breaker) 및 반대 신호 검증 적용",
        ),
        (
            "irreversible_high_speed",
            triggers.irreversible_high_speed,
            "고속·비가역 실행 (Speed & Irreversibility)",
            "사전 승인 관문, 실행 지연(Cooling-off), 긴급정지(Kill-Switch) 및 단계적 자동화",
        ),
        (
            "low_substitutability",
            triggers.low_substitutability,
            "대체 곤란성 (Low Substitutability)",
            "출구전략·최소 서비스 모드(Minimum Viable Ops)·데이터/프롬프트 이전권 확보",
        ),
        (
            "cascading_attack_or_error",
            triggers.cascading_attack_or_error,
            "공격·오류 전파 (Cascading Propagation)",
            "격리 단위 축소, 모델 버전 고정(Pinning), 변경 검증 및 영향범위 역조회 체계 구축",
        ),
    ];

    checks
        .into_iter()
        .filter(|(_, active, _, _)| *active)
        .map(|(trigger, _, name, action)| ActiveStabilityTrigger {
            trigger: trigger.to_string(),
            name: name.to_string(),
            action: action.to_string(),
        })
        .collect()
}

/// Run the full K-FAIR quantitative risk scoring, tiering, and override engine.
pub fn assess_risk(inp: &RiskAssessmentInput, today: Option<NaiveDate>) -> RiskAssessmentResult {
    let today = today.unwrap_or_else(|| Local::now().date_naive());

    let total_weight = round_dp(inp.items.iter().map(|it| it.max_weight).sum(), 2);
    let mut judgment_flags = Vec::new();
    if (total_weight - 100.0).abs() > 0.01 {
        judgment_flags.push(format!(
            "배점 합계가 100점이 아닙니다({}점). 평가 착수 전 위원회 승인 여부를 확인하세요.",
            total_weight
        ));
    }

    let default_weights: HashMap<&str, f64> = DEFAULT_RISK_ITEMS
        .iter()
        .map(|x| (x.item_id, x.max_weight))
        .collect();

    let weights_modified = inp.items.iter().any(|it| {
        let def = default_weights
            .get(it.item_id.as_str())
            .copied()
            .unwrap_or(it.max_weight);
        (it.max_weight - def).abs() > 0.01
    });

    if weights_modified
        && inp
            .service
            .weight_override_approved_by
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
    {
        judgment_flags.push(
            "기본 배점(20/30/20/30)이 변경되었으나 평가 전 위원회 승인 근거(weight_override_approved_by)가 누락되었습니다.".to_string(),
        );
    }

    let mut principle_breakdown: BTreeMap<String, PrincipleBreakdown> = PrincipleKey::ALL
        .iter()
        .map(|p| {
            (
                p.as_str().to_string(),
                PrincipleBreakdown {
                    max_weight: 0.0,
                    inherent: 0.0,
                    residual: 0.0,
                    mitigation_pct: 0.0,
                },
            )
        })
        .collect();

    let mut item_results = Vec::with_capacity(inp.items.len());
    let mut inherent_total = 0.0;
    let mut residual_total = 0.0;

    for it in &inp.items {
        let inh = it.inherent_score();
        let res = it.residual_score();
        let eff_mit = it.effective_mitigation();
        inherent_total += inh;
        residual_total += res;

        if let Some(pb) = principle_breakdown.get_mut(it.principle.as_str()) {
            pb.max_weight = round_dp(pb.max_weight + it.max_weight, 2);
            pb.inherent = round_dp(pb.inherent + inh, 2);
            pb.residual = round_dp(pb.residual + res, 2);
        }

        if eff_mit >= 0.5 && it.evidence_ref.trim().is_empty() {
            judgment_flags.push(format!(
                "[{} {}] 경감 이행률 {}% 주장 대비 증적 참조(evidence_ref)가 비어 있습니다.",
                it.item_id,
                it.name_ko,
                (eff_mit * 100.0) as i64
            ));
        }
        if !it.judgment_note.trim().is_empty() {
            judgment_flags.push(format!(
                "[{} 판단 신고] {}",
                it.item_id,
                it.judgment_note.trim()
            ));
        }

        item_results.push(ItemAssessmentOutput {
            item_id: it.item_id.clone(),
            principle: it.principle.as_str().to_string(),
            name_ko: it.name_ko.clone(),
            name_en: it.name_en.clone(),
            max_weight: it.max_weight,
            exposure_ratio: it.exposure_ratio,
            inherent_score: inh,
            mitigation_rate: eff_mit,
            residual_score: res,
            evidence_ref: it.evidence_ref.clone(),
        });
    }

    for pb in principle_breakdown.values_mut() {
        if pb.inherent > 0.0 {
            pb.mitigation_pct = round_dp((1.0 - pb.residual / pb.inherent) * 100.0, 1);
        }
    }

    inherent_total = round_dp(inherent_total, 2);
    residual_total = round_dp(residual_total, 2);
    let mitigation_reduction = round_dp(inherent_total - residual_total, 2);

    let base_tier = score_to_tier(residual_total);
    let mut final_tier = base_tier;
    let mut overrides = Vec::new();

    // Override Rule 1: Korea AI Basic Act High-Impact AI -> minimum HIGH
    let hi_result = evaluate_high_impact(&inp.high_impact);
    if hi_result.is_high_impact && final_tier.rank() < RiskTier::High.rank() {
        final_tier = RiskTier::High;
        overrides.push(format!(
            "규칙 1 (고영향 AI 자동 편입): 정량 등급({})에서 최소 HIGH 등급으로 자동 상향",
            base_tier
        ));
    }

    // Override Rule 2: L5 Financial Stability Qualitative Triggers -> CRITICAL / Launch Review
    let active_stability = evaluate_stability_triggers(&inp.stability_triggers);
    if active_stability.len() >= 2
        || (active_stability.len() == 1
            && (inp.stability_triggers.irreversible_high_speed
                || inp.stability_triggers.market_herding_or_correlation))
    {
        if final_tier.rank() < RiskTier::Critical.rank() {
            final_tier = RiskTier::Critical;
        }
        overrides.push(format!(
            "규칙 2 (금융안정 정성 트리거 {}건 작동): 점수와 무관하게 출시 재검토(CRITICAL) 상향",
            active_stability.len()
        ));
    } else if active_stability.len() == 1 {
        if final_tier.rank() < RiskTier::High.rank() {
            final_tier = RiskTier::High;
        }
        overrides.push(format!(
            "규칙 2 (금융안정 정성 트리거 1건 작동: {}): 최소 HIGH 및 위원회 의견서 상향",
            active_stability[0].name
        ));
    }

    // Override Rule 3: Re-assessment triggers & 12-month expiry check
    let rt = &inp.reassessment_triggers;
    let mut active_reassess = Vec::new();
    if rt.model_or_version_changed {
        active_reassess.push("모델 또는 버전 교체".to_string());
    }
    if rt.new_data_sources_added {
        active_reassess.push("신규 학습·참조 데이터 추가".to_string());
    }
    if rt.customer_or_channel_expanded {
        active_reassess.push("대상 고객군 또는 제공 채널 확장".to_string());
    }
    if rt.output_delivery_changed {
        active_reassess.push("산출물 전달 경로·의사결정 연계 방식 변경".to_string());
    }
    if rt.vendor_base_model_changed {
        active_reassess.push("외부 벤더 기반 모델(Foundation Model) 변경".to_string());
    }
    if rt.drift_threshold_breached {
        active_reassess.push("데이터/개념 드리프트(PSI 등) 임계치 초과".to_string());
    }
    if let Some(last_date) = rt.last_assessed_date {
        let days_elapsed = (today - last_date).num_days();
        if days_elapsed >= rt.expiry_months * 30 {
            active_reassess.push(format!(
                "정기 재평가 시효 경과 ({}일 경과 / 기준 {}개월)",
                days_elapsed, rt.expiry_months
            ));
        }
    }

    let recommended_human_oversight = match final_tier {
        RiskTier::Low => "HIC (Human-in-Command) / 사후 모니터링",
        RiskTier::Medium => "HOTL (Human-on-the-Loop) / 임계치 경보 및 샘플 검토",
        RiskTier::High => {
            "HITL (Human-in-the-Loop) / 사전·실시간 개입, 오버라이드 로그 & Kill-Switch 필수"
        }
        RiskTier::Critical => "강화 HITL + 위원회 출시 재검토 + 이중 승인 관문 + 수동 백업 의무화",
    }
    .to_string();

    RiskAssessmentResult {
        service: inp.service.clone(),
        inherent_total,
        residual_total,
        mitigation_reduction,
        principle_breakdown,
        item_results,
        base_tier,
        final_tier,
        tier_overrides_applied: overrides,
        high_impact_result: hi_result,
        active_stability_triggers: active_stability,
        active_reassessment_triggers: active_reassess,
        required_controls: tier_controls(final_tier),
        recommended_human_oversight,
        judgment_audit_flags: judgment_flags,
    }
}

/// Evaluate a batch of AI services in parallel using Rayon.
pub fn assess_risk_batch(
    inputs: &[RiskAssessmentInput],
    today: Option<NaiveDate>,
) -> Vec<RiskAssessmentResult> {
    inputs
        .par_iter()
        .map(|inp| assess_risk(inp, today))
        .collect()
}

/// Decompose scoring discrepancies between 1st-line (business) and 2nd-line (risk org).
///
/// Uses exact additive Shapley-style decomposition:
///   R2 - R1 = (I2 - I1) * (1 - (m1 + m2)/2) + ((I1 + I2)/2) * (m1 - m2)
pub fn calibrate_assessments(
    usecase_id: &str,
    first_line_items: &[RiskItemAssessment],
    second_line_items: &[RiskItemAssessment],
) -> ValidationGapReport {
    let map1: HashMap<&str, &RiskItemAssessment> = first_line_items
        .iter()
        .map(|it| (it.item_id.as_str(), it))
        .collect();
    let map2: HashMap<&str, &RiskItemAssessment> = second_line_items
        .iter()
        .map(|it| (it.item_id.as_str(), it))
        .collect();

    let mut all_ids: Vec<&str> = Vec::new();
    for it in first_line_items.iter().chain(second_line_items.iter()) {
        if !all_ids.contains(&it.item_id.as_str()) {
            all_ids.push(it.item_id.as_str());
        }
    }

    let mut comparisons = Vec::new();
    let mut sum_r1 = 0.0;
    let mut sum_r2 = 0.0;
    let mut sum_interp = 0.0;
    let mut sum_mit = 0.0;

    for item_id in all_ids {
        let (Some(a), Some(b)) = (map1.get(item_id), map2.get(item_id)) else {
            continue;
        };
        let (i1, i2) = (a.inherent_score(), b.inherent_score());
        let (m1, m2) = (a.effective_mitigation(), b.effective_mitigation());
        let (r1, r2) = (a.residual_score(), b.residual_score());

        let total_gap = round_dp(r2 - r1, 2);
        let interp_gap = round_dp((i2 - i1) * (1.0 - (m1 + m2) / 2.0), 2);
        let mit_gap = round_dp(((i1 + i2) / 2.0) * (m1 - m2), 2);

        let cause = if total_gap.abs() < 0.01 {
            "일치"
        } else if interp_gap.abs() > mit_gap.abs() * 1.2 {
            "문항 해석 격차 (Exposure 해석 차이)"
        } else if mit_gap.abs() > interp_gap.abs() * 1.2 {
            "경감 이행률 인정 격차 (인정 기준서 차이)"
        } else {
            "복합 격차 (해석 + 이행률)"
        };

        sum_r1 += r1;
        sum_r2 += r2;
        sum_interp += interp_gap;
        sum_mit += mit_gap;

        comparisons.push(CalibrationItemComparison {
            item_id: item_id.to_string(),
            name_ko: a.name_ko.clone(),
            first_line_residual: r1,
            second_line_residual: r2,
            total_gap,
            interpretation_gap: interp_gap,
            mitigation_recognition_gap: mit_gap,
            dominant_cause: cause.to_string(),
        });
    }

    sum_r1 = round_dp(sum_r1, 2);
    sum_r2 = round_dp(sum_r2, 2);
    sum_interp = round_dp(sum_interp, 2);
    sum_mit = round_dp(sum_mit, 2);
    let t1 = score_to_tier(sum_r1);
    let t2 = score_to_tier(sum_r2);

    let mut recs = Vec::new();
    if sum_interp.abs() >= 3.0 {
        recs.push(
            "문항 해석 격차가 큽니다: '이용 계획 없음'이 아닌 '기술적 접근·발생 가능 구조' 기준으로 채점 기준서를 명문화하세요.".to_string(),
        );
    }
    if sum_mit.abs() >= 3.0 {
        recs.push(
            "경감 이행률 인정 격차가 큽니다: 문서 수립(20%)·시범 운영(50%)·실측 로그 확보(80%)·독립 검증(100%)의 사전 인정 기준서를 위원회 승인 후 적용하세요.".to_string(),
        );
    }
    if t1 != t2 {
        recs.push(format!(
            "등급 불일치 발생({} vs {}): 2단 검증 구조에 따라 전담조직 검증안({})을 기준으로 캘리브레이션 세션을 개최하고 이견 이력을 보존하세요.",
            t1, t2, t2
        ));
    }
    if recs.is_empty() {
        recs.push(
            "1선과 2선 평가 간 유의미한 격차가 없습니다. 캘리브레이션 결과를 기준선으로 보관하세요."
                .to_string(),
        );
    }

    ValidationGapReport {
        usecase_id: usecase_id.to_string(),
        first_line_total: sum_r1,
        second_line_total: sum_r2,
        total_score_gap: round_dp(sum_r2 - sum_r1, 2),
        first_line_tier: t1,
        second_line_tier: t2,
        tier_mismatch: t1 != t2,
        interpretation_gap_sum: sum_interp,
        mitigation_gap_sum: sum_mit,
        item_comparisons: comparisons,
        calibration_recommendations: recs,
    }
}
