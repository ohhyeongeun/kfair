//! K-FAIR L5 Supply Chain, 3-Ledger Reconciliation, AI/ML-BOM & Resilience Engine.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::models::{
    round_dp, BOMComponent, CommonCauseCluster, OperationalBaselineEntry, ReconciliationFinding,
    ResilienceDrillScenario, SupplyChainInput, SupplyChainKris, SupplyChainRiskReport,
    ThirdPartyEntry, UnverifiedBackup,
};

pub fn resilience_drill_library() -> Vec<ResilienceDrillScenario> {
    vec![
        ResilienceDrillScenario {
            scenario_id: "DRILL-01".into(),
            title: "공통 파운데이션 모델 제공자 전면 장애".into(),
            injection: "평일 오전 9시 외부 LLM API 전면 중단, 복구 전망 불명, 30분 내 영향 보고 요구".into(),
            controls_tested: "BOM 역조회, 중요 서비스 영향 수 산정, 백업 전환, 감독보고 트리거·양식".into(),
        },
        ResilienceDrillScenario {
            scenario_id: "DRILL-02".into(),
            title: "무통보 모델 업데이트 (Silent Model Drift)".into(),
            injection: "모델 별칭(:latest) 유지 상태에서 정확도·거절률·안전필터 급변 발생".into(),
            controls_tested: "변경 탐지, 카나리/시험기간 검증, 즉시 롤백, 영향 고객 역조회".into(),
        },
        ResilienceDrillScenario {
            scenario_id: "DRILL-03".into(),
            title: "RAG 문서 저장소 오염 및 간접 프롬프트 인젝션".into(),
            injection: "공식 문서 저장소에 악성 지시문 또는 폐지된 구버전 상품약관 유입".into(),
            controls_tested: "문서 격리, 출처 대조, RAG 수명관리, 오안내 고객 정정·구제".into(),
        },
        ResilienceDrillScenario {
            scenario_id: "DRILL-04".into(),
            title: "오픈소스 추론 서버·라이브러리 공통 취약점(CVE)".into(),
            injection: "핵심 추론 엔진/에이전트 프레임워크의 치명적 원격코드실행 취약점 공개".into(),
            controls_tested: "SBOM/AI-ML-BOM 영향 범위 즉시 조회, 긴급 패치·완화, 서비스 격리".into(),
        },
        ResilienceDrillScenario {
            scenario_id: "DRILL-05".into(),
            title: "AI 에이전트 무승인 비가역 실행 시도".into(),
            injection: "권한 연쇄 또는 승인 우회로 대외 발신·자금 이체·주문 실행 시도".into(),
            controls_tested: "권한 즉시 회수, 긴급정지(Kill-Switch), 불변로그 재구성, 승인 관문 검증".into(),
        },
        ResilienceDrillScenario {
            scenario_id: "DRILL-06".into(),
            title: "외부 API·하위 수탁자 데이터/프롬프트 유출".into(),
            injection: "외부 모델 공급자 로그 또는 하위 수탁자에서 고객 민감정보 노출 확인".into(),
            controls_tested: "비학습·비보유 설정 확인, 사고 통지, 개인정보 유출 신고 및 고객 보호".into(),
        },
    ]
}

/// Reconcile the 3 ledgers (Registry, AI/ML-BOM, Operational Baseline) & compute L5 KRIs.
pub fn analyze_supply_chain(inp: &SupplyChainInput) -> SupplyChainRiskReport {
    let reg_keys: HashMap<(&str, &str), &ThirdPartyEntry> = inp
        .third_party_registry
        .iter()
        .map(|r| ((r.usecase_id.as_str(), r.component_id.as_str()), r))
        .collect();
    let bom_keys: HashMap<(&str, &str), &BOMComponent> = inp
        .bom_components
        .iter()
        .map(|b| ((b.usecase_id.as_str(), b.component_id.as_str()), b))
        .collect();
    let ops_keys: HashMap<(&str, &str), &OperationalBaselineEntry> = inp
        .operational_baselines
        .iter()
        .map(|o| ((o.usecase_id.as_str(), o.component_id.as_str()), o))
        .collect();

    let mut all_keys: BTreeSet<(&str, &str)> = BTreeSet::new();
    all_keys.extend(reg_keys.keys().copied());
    all_keys.extend(bom_keys.keys().copied());
    all_keys.extend(ops_keys.keys().copied());

    let mut findings = Vec::new();
    for key in all_keys {
        let (uc_id, comp_id) = key;
        let reg = reg_keys.get(&key).copied();
        let bom = bom_keys.get(&key).copied();
        let ops = ops_keys.get(&key).copied();

        if ops.is_some() && bom.is_none() {
            findings.push(ReconciliationFinding {
                usecase_id: uc_id.to_string(),
                component_id: comp_id.to_string(),
                category: "구성 누락 (BOM Missing)".into(),
                severity: "HIGH".into(),
                detail: "운영 기준선에 실행 중이나 AI/ML-BOM에 미등록된 섀도우 구성요소입니다."
                    .into(),
            });
        }

        if let Some(b) = bom {
            let prov_lower = b.provider.to_lowercase();
            if reg.is_none()
                && prov_lower != "in-house"
                && prov_lower != "internal"
                && prov_lower != "자체"
            {
                findings.push(ReconciliationFinding {
                    usecase_id: uc_id.to_string(),
                    component_id: comp_id.to_string(),
                    category: "계약 누락 (Contract Missing)".into(),
                    severity: "HIGH".into(),
                    detail: format!(
                        "외부 공급자({}) 기술 구성요소이나 제3자 계약 등록부에 누락되었습니다.",
                        b.provider
                    ),
                });
            }
        }

        if reg.is_some() && bom.is_none() {
            findings.push(ReconciliationFinding {
                usecase_id: uc_id.to_string(),
                component_id: comp_id.to_string(),
                category: "기술 의존 미매핑 (BOM Gap)".into(),
                severity: "MEDIUM".into(),
                detail: "계약 등록부에 존재하나 하위 기반 모델·임베딩·리전 등 AI/ML-BOM 명세가 없습니다."
                    .into(),
            });
        }

        if let (Some(b), Some(o)) = (bom, ops) {
            if b.exact_version != o.active_version {
                findings.push(ReconciliationFinding {
                    usecase_id: uc_id.to_string(),
                    component_id: comp_id.to_string(),
                    category: "운영 미승인 변경 (Baseline Drift)".into(),
                    severity: "CRITICAL".into(),
                    detail: format!(
                        "승인된 BOM 버전({})과 현재 운영 버전({})이 불일치합니다.",
                        b.exact_version, o.active_version
                    ),
                });
            }
        }

        if let Some(r) = reg {
            if !r.subprocessors_known {
                findings.push(ReconciliationFinding {
                    usecase_id: uc_id.to_string(),
                    component_id: comp_id.to_string(),
                    category: "재위탁 불명 (Unknown Subprocessor)".into(),
                    severity: "HIGH".into(),
                    detail: format!(
                        "{}({})의 하위 수탁자 사슬이 확인되지 않았습니다.",
                        r.vendor_name, r.service_name
                    ),
                });
            }
            if !r.audit_right_in_contract || !r.exit_clause_defined {
                findings.push(ReconciliationFinding {
                    usecase_id: uc_id.to_string(),
                    component_id: comp_id.to_string(),
                    category: "계약 특약 미흡 (Audit/Exit Clause Gap)".into(),
                    severity: "MEDIUM".into(),
                    detail: format!(
                        "{}: 감사권({}) 또는 출구·삭제 특약({}) 보강 필요.",
                        r.vendor_name, r.audit_right_in_contract, r.exit_clause_defined
                    ),
                });
            }
        }
    }

    // Common-Cause Concentration Analysis
    let mut family_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut plane_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut provider_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for b in &inp.bom_components {
        family_map
            .entry(format!("model_family:{}", b.model_family))
            .or_default()
            .insert(b.usecase_id.clone());
        provider_map
            .entry(format!("provider:{}", b.provider))
            .or_default()
            .insert(b.usecase_id.clone());
        let plane_id = if b.control_plane_id.is_empty() {
            format!("{}:{}", b.provider, b.cloud_region)
        } else {
            b.control_plane_id.clone()
        };
        plane_map
            .entry(format!("control_plane:{}", plane_id))
            .or_default()
            .insert(b.usecase_id.clone());
    }

    let mut all_usecases: BTreeSet<&str> = BTreeSet::new();
    for b in &inp.bom_components {
        all_usecases.insert(&b.usecase_id);
    }
    for r in &inp.third_party_registry {
        all_usecases.insert(&r.usecase_id);
    }
    let total_usecases = all_usecases.len().max(1);

    let mut clusters = Vec::new();
    let mut spofs = Vec::new();

    for source_map in [&family_map, &plane_map, &provider_map] {
        for (axis_key, ucs) in source_map {
            let share_pct = round_dp(ucs.len() as f64 / total_usecases as f64 * 100.0, 1);
            let entry = CommonCauseCluster {
                common_cause: axis_key.clone(),
                affected_usecases: ucs.iter().cloned().collect(),
                usecase_count: ucs.len(),
                concentration_pct: share_pct,
            };
            if ucs.len() >= 2 && share_pct >= 40.0 {
                spofs.push(entry.clone());
            }
            clusters.push(entry);
        }
    }

    clusters.sort_by(|a, b| {
        b.concentration_pct
            .partial_cmp(&a.concentration_pct)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.common_cause.cmp(&b.common_cause))
    });

    let mut alias_violations = Vec::new();
    let mut unverified_backups = Vec::new();

    for b in &inp.bom_components {
        if b.uses_mutable_alias || b.exact_version.to_lowercase().contains("latest") {
            alias_violations.push(format!(
                "{}/{} ({})",
                b.usecase_id, b.component_id, b.exact_version
            ));
        }

        let has_backup = b
            .fallback_component_id
            .as_deref()
            .map(|s| !s.is_empty())
            .unwrap_or(false);
        if !(has_backup
            && b.fallback_drilled_recently
            && b.fallback_verification_criteria_defined)
        {
            let mut missing_reqs = Vec::new();
            if !has_backup {
                missing_reqs.push("백업 보유".to_string());
            }
            if !b.fallback_drilled_recently {
                missing_reqs.push("최근 전환훈련".to_string());
            }
            if !b.fallback_verification_criteria_defined {
                missing_reqs.push("전환 후 검증기준".to_string());
            }
            unverified_backups.push(UnverifiedBackup {
                usecase_id: b.usecase_id.clone(),
                component_id: b.component_id.clone(),
                missing_requirements: missing_reqs,
            });
        }
    }

    let unknown_subproc_rate = if inp.third_party_registry.is_empty() {
        0.0
    } else {
        let count = inp
            .third_party_registry
            .iter()
            .filter(|r| !r.subprocessors_known)
            .count();
        round_dp(
            count as f64 / inp.third_party_registry.len() as f64 * 100.0,
            1,
        )
    };

    let max_single_concentration = clusters
        .iter()
        .map(|c| c.concentration_pct)
        .fold(0.0_f64, f64::max);

    let mutable_alias_pct = if inp.bom_components.is_empty() {
        0.0
    } else {
        round_dp(
            alias_violations.len() as f64 / inp.bom_components.len() as f64 * 100.0,
            1,
        )
    };

    let unverified_backup_pct = if inp.bom_components.is_empty() {
        0.0
    } else {
        round_dp(
            unverified_backups.len() as f64 / inp.bom_components.len() as f64 * 100.0,
            1,
        )
    };

    let avg_log_completeness = if inp.operational_baselines.is_empty() {
        0.0
    } else {
        let sum: f64 = inp
            .operational_baselines
            .iter()
            .map(|o| o.required_log_fields_pct)
            .sum();
        round_dp(sum / inp.operational_baselines.len() as f64, 1)
    };

    let kris = SupplyChainKris {
        subprocessor_unknown_rate_pct: unknown_subproc_rate,
        max_common_cause_concentration_pct: max_single_concentration,
        mutable_alias_rate_pct: mutable_alias_pct,
        unverified_backup_rate_pct: unverified_backup_pct,
        avg_log_completeness_pct: avg_log_completeness,
        reconciliation_gap_count: findings.len(),
    };

    SupplyChainRiskReport {
        reconciliation_findings: findings,
        common_cause_clusters: clusters,
        single_points_of_failure: spofs,
        mutable_alias_violations: alias_violations,
        unverified_backups,
        kris,
        resilience_drill_scenarios: resilience_drill_library(),
    }
}
