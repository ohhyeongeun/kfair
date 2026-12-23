"""K-FAIR L5 Supply Chain, 3-Ledger Reconciliation, AI/ML-BOM & Resilience Engine."""

from __future__ import annotations

from collections import defaultdict

from kfair.models import SupplyChainInput, SupplyChainRiskReport

RESILIENCE_DRILL_LIBRARY: list[dict[str, str]] = [
    {
        "scenario_id": "DRILL-01",
        "title": "공통 파운데이션 모델 제공자 전면 장애",
        "injection": "평일 오전 9시 외부 LLM API 전면 중단, 복구 전망 불명, 30분 내 영향 보고 요구",
        "controls_tested": "BOM 역조회, 중요 서비스 영향 수 산정, 백업 전환, 감독보고 트리거·양식",
    },
    {
        "scenario_id": "DRILL-02",
        "title": "무통보 모델 업데이트 (Silent Model Drift)",
        "injection": "모델 별칭(:latest) 유지 상태에서 정확도·거절률·안전필터 급변 발생",
        "controls_tested": "변경 탐지, 카나리/시험기간 검증, 즉시 롤백, 영향 고객 역조회",
    },
    {
        "scenario_id": "DRILL-03",
        "title": "RAG 문서 저장소 오염 및 간접 프롬프트 인젝션",
        "injection": "공식 문서 저장소에 악성 지시문 또는 폐지된 구버전 상품약관 유입",
        "controls_tested": "문서 격리, 출처 대조, RAG 수명관리, 오안내 고객 정정·구제",
    },
    {
        "scenario_id": "DRILL-04",
        "title": "오픈소스 추론 서버·라이브러리 공통 취약점(CVE)",
        "injection": "핵심 추론 엔진/에이전트 프레임워크의 치명적 원격코드실행 취약점 공개",
        "controls_tested": "SBOM/AI-ML-BOM 영향 범위 즉시 조회, 긴급 패치·완화, 서비스 격리",
    },
    {
        "scenario_id": "DRILL-05",
        "title": "AI 에이전트 무승인 비가역 실행 시도",
        "injection": "권한 연쇄 또는 승인 우회로 대외 발신·자금 이체·주문 실행 시도",
        "controls_tested": "권한 즉시 회수, 긴급정지(Kill-Switch), 불변로그 재구성, 승인 관문 검증",
    },
    {
        "scenario_id": "DRILL-06",
        "title": "외부 API·하위 수탁자 데이터/프롬프트 유출",
        "injection": "외부 모델 공급자 로그 또는 하위 수탁자에서 고객 민감정보 노출 확인",
        "controls_tested": "비학습·비보유 설정 확인, 사고 통지, 개인정보 유출 신고 및 고객 보호",
    },
]


def analyze_supply_chain(inp: SupplyChainInput) -> SupplyChainRiskReport:
    """Reconcile the 3 ledgers (Registry, AI/ML-BOM, Operational Baseline) & compute L5 KRIs."""
    reg_keys = {(r.usecase_id, r.component_id): r for r in inp.third_party_registry}
    bom_keys = {(b.usecase_id, b.component_id): b for b in inp.bom_components}
    ops_keys = {(o.usecase_id, o.component_id): o for o in inp.operational_baselines}

    all_keys = sorted(set(reg_keys) | set(bom_keys) | set(ops_keys))

    findings: list[dict[str, str]] = []
    for key in all_keys:
        uc_id, comp_id = key
        in_reg = key in reg_keys
        in_bom = key in bom_keys
        in_ops = key in ops_keys

        if in_ops and not in_bom:
            findings.append(
                {
                    "usecase_id": uc_id,
                    "component_id": comp_id,
                    "category": "구성 누락 (BOM Missing)",
                    "severity": "HIGH",
                    "detail": "운영 기준선에 실행 중이나 AI/ML-BOM에 미등록된 섀도우 구성요소입니다.",
                }
            )
        if in_bom and not in_reg and bom_keys[key].provider.lower() not in ("in-house", "internal", "자체"):
            findings.append(
                {
                    "usecase_id": uc_id,
                    "component_id": comp_id,
                    "category": "계약 누락 (Contract Missing)",
                    "severity": "HIGH",
                    "detail": f"외부 공급자({bom_keys[key].provider}) 기술 구성요소이나 제3자 계약 등록부에 누락되었습니다.",
                }
            )
        if in_reg and not in_bom:
            findings.append(
                {
                    "usecase_id": uc_id,
                    "component_id": comp_id,
                    "category": "기술 의존 미매핑 (BOM Gap)",
                    "severity": "MEDIUM",
                    "detail": "계약 등록부에 존재하나 하위 기반 모델·임베딩·리전 등 AI/ML-BOM 명세가 없습니다.",
                }
            )
        if in_bom and in_ops:
            b = bom_keys[key]
            o = ops_keys[key]
            if b.exact_version != o.active_version:
                findings.append(
                    {
                        "usecase_id": uc_id,
                        "component_id": comp_id,
                        "category": "운영 미승인 변경 (Baseline Drift)",
                        "severity": "CRITICAL",
                        "detail": f"승인된 BOM 버전({b.exact_version})과 현재 운영 버전({o.active_version})이 불일치합니다.",
                    }
                )
        if in_reg:
            r = reg_keys[key]
            if not r.subprocessors_known:
                findings.append(
                    {
                        "usecase_id": uc_id,
                        "component_id": comp_id,
                        "category": "재위탁 불명 (Unknown Subprocessor)",
                        "severity": "HIGH",
                        "detail": f"{r.vendor_name}({r.service_name})의 하위 수탁자 사슬이 확인되지 않았습니다.",
                    }
                )
            if not r.audit_right_in_contract or not r.exit_clause_defined:
                findings.append(
                    {
                        "usecase_id": uc_id,
                        "component_id": comp_id,
                        "category": "계약 특약 미흡 (Audit/Exit Clause Gap)",
                        "severity": "MEDIUM",
                        "detail": f"{r.vendor_name}: 감사권({r.audit_right_in_contract}) 또는 출구·삭제 특약({r.exit_clause_defined}) 보강 필요.",
                    }
                )

    # Common-Cause Concentration Analysis (count shared failure points, NOT just vendor names!)
    family_map: dict[str, set[str]] = defaultdict(set)
    plane_map: dict[str, set[str]] = defaultdict(set)
    provider_map: dict[str, set[str]] = defaultdict(set)

    for b in inp.bom_components:
        family_key = f"model_family:{b.model_family}"
        family_map[family_key].add(b.usecase_id)
        provider_map[f"provider:{b.provider}"].add(b.usecase_id)
        plane_id = b.control_plane_id or f"{b.provider}:{b.cloud_region}"
        plane_map[f"control_plane:{plane_id}"].add(b.usecase_id)

    clusters: list[dict[str, object]] = []
    spofs: list[dict[str, object]] = []

    all_usecases = {b.usecase_id for b in inp.bom_components} | {r.usecase_id for r in inp.third_party_registry}
    total_usecases = max(len(all_usecases), 1)

    for source_map in (family_map, plane_map, provider_map):
        for axis_key, ucs in source_map.items():
            share_pct = round(len(ucs) / total_usecases * 100.0, 1)
            entry = {
                "common_cause": axis_key,
                "affected_usecases": sorted(ucs),
                "usecase_count": len(ucs),
                "concentration_pct": share_pct,
            }
            clusters.append(entry)
            if len(ucs) >= 2 and share_pct >= 40.0:
                spofs.append(entry)

    # Mutable alias violations (e.g., :latest) & Unverified backup 3-requirements check
    alias_violations: list[str] = []
    unverified_backups: list[dict[str, object]] = []

    for b in inp.bom_components:
        if b.uses_mutable_alias or "latest" in b.exact_version.lower():
            alias_violations.append(f"{b.usecase_id}/{b.component_id} ({b.exact_version})")

        has_backup = bool(b.fallback_component_id)
        if not (has_backup and b.fallback_drilled_recently and b.fallback_verification_criteria_defined):
            missing_reqs = []
            if not has_backup:
                missing_reqs.append("백업 보유")
            if not b.fallback_drilled_recently:
                missing_reqs.append("최근 전환훈련")
            if not b.fallback_verification_criteria_defined:
                missing_reqs.append("전환 후 검증기준")
            unverified_backups.append(
                {
                    "usecase_id": b.usecase_id,
                    "component_id": b.component_id,
                    "missing_requirements": missing_reqs,
                }
            )

    # Compute L5 KRIs (Table 12-11)
    total_reg = max(len(inp.third_party_registry), 1)
    total_bom = max(len(inp.bom_components), 1)
    total_ops = max(len(inp.operational_baselines), 1)

    unknown_subproc_rate = round(
        sum(1 for r in inp.third_party_registry if not r.subprocessors_known) / total_reg * 100.0, 1
    ) if inp.third_party_registry else 0.0

    max_single_concentration = max((float(c["concentration_pct"]) for c in clusters), default=0.0)
    mutable_alias_pct = round(len(alias_violations) / total_bom * 100.0, 1) if inp.bom_components else 0.0
    unverified_backup_pct = round(len(unverified_backups) / total_bom * 100.0, 1) if inp.bom_components else 0.0
    avg_log_completeness = round(
        sum(o.required_log_fields_pct for o in inp.operational_baselines) / total_ops, 1
    ) if inp.operational_baselines else 0.0

    kris = {
        "subprocessor_unknown_rate_pct": unknown_subproc_rate,
        "max_common_cause_concentration_pct": max_single_concentration,
        "mutable_alias_rate_pct": mutable_alias_pct,
        "unverified_backup_rate_pct": unverified_backup_pct,
        "avg_log_completeness_pct": avg_log_completeness,
        "reconciliation_gap_count": len(findings),
    }

    return SupplyChainRiskReport(
        reconciliation_findings=findings,
        common_cause_clusters=sorted(clusters, key=lambda x: -float(x["concentration_pct"])),
        single_points_of_failure=spofs,
        mutable_alias_violations=alias_violations,
        unverified_backups=unverified_backups,
        kris=kris,
        resilience_drill_scenarios=RESILIENCE_DRILL_LIBRARY,
    )
