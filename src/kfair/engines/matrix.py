"""K-FAIR 5x6 Matrix (30-Cell) Gap Analyzer & AI Risk Temple Diagnostics."""

from __future__ import annotations

from kfair.models import (
    CellStatus,
    KFairLayer,
    LifecycleStage,
    MatrixCellInput,
    MatrixGapReport,
)

LAYER_META: dict[KFairLayer, dict[str, str]] = {
    KFairLayer.L1: {
        "name_ko": "L1 가치·법규",
        "name_en": "Values & Legality",
        "temple_part": "초석 (Foundation Stone)",
        "question": "우리는 무엇을 지키는가?",
    },
    KFairLayer.L2: {
        "name_ko": "L2 경영시스템·거버넌스",
        "name_en": "Management System & Governance",
        "temple_part": "기단 및 관통 기둥 (Stylobate & GOVERN Pillar)",
        "question": "누가 책임지고 부결할 수 있는가?",
    },
    KFairLayer.L3: {
        "name_ko": "L3 리스크 프로세스·측정",
        "name_en": "Risk Process & Measurement",
        "temple_part": "세 기둥 (MAP · MEASURE · MANAGE)",
        "question": "얼마나 위험하며 어떻게 측정하는가?",
    },
    KFairLayer.L4: {
        "name_ko": "L4 실행 통제·보안·설명",
        "name_en": "Execution Controls, XAI & Security",
        "temple_part": "기둥 상부 통제 띠 (Control Band)",
        "question": "어떻게 통제하고 로그로 증명하는가?",
    },
    KFairLayer.L5: {
        "name_ko": "L5 금융안정·제3자·공급망",
        "name_en": "Financial Stability & Supply Chain",
        "temple_part": "지붕 보 (Roof Beam — FSB 4 Vulnerabilities)",
        "question": "시스템 전체와 공급망은 안전한가?",
    },
}

STAGE_META: dict[LifecycleStage, dict[str, str]] = {
    LifecycleStage.S1_PLANNING: {"label": "① 기획·설계", "en": "Plan & Design"},
    LifecycleStage.S2_DATA: {"label": "② 데이터 수집·처리", "en": "Data Collection"},
    LifecycleStage.S3_DEVELOPMENT: {"label": "③ 모델 개발", "en": "Model Development"},
    LifecycleStage.S4_IMPLEMENTATION: {"label": "④ 시스템 구현", "en": "System Implementation"},
    LifecycleStage.S5_OPERATION: {"label": "⑤ 운영·모니터링", "en": "Operation & Monitoring"},
    LifecycleStage.S6_RETIREMENT: {"label": "⑥ 폐기·재평가", "en": "Decommission & Re-assess"},
}

# Canonical 5x6 (30 cells) reference catalog: activity, typical owner, evidence, pre_launch_mandatory
MATRIX_CATALOG: dict[tuple[KFairLayer, LifecycleStage], dict[str, object]] = {
    # L1: Values & Legality
    (KFairLayer.L1, LifecycleStage.S1_PLANNING): {
        "activity": "적용 법규 매핑·고영향 AI 2단계 판정·사업자 지위 확정",
        "owner": "준법감시부 / 사업부",
        "evidence": "법령 매핑표, 고영향 AI 판정서, 사업자 지위 판별서",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L1, LifecycleStage.S2_DATA): {
        "activity": "개인정보·신용정보 수집 적법성 및 민감정보·대리변수 점검",
        "owner": "개인정보보호팀 / 데이터팀",
        "evidence": "데이터 적법성 검토서, 대리변수 스크리닝 보고서",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L1, LifecycleStage.S3_DEVELOPMENT): {
        "activity": "공정성 기준선 및 이해상충 방지 정책 반영",
        "owner": "AI개발팀 / 준법감시부",
        "evidence": "공정성 지표 기준서, 이해상충 검토 기록",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L1, LifecycleStage.S4_IMPLEMENTATION): {
        "activity": "고객 사전고지·AI 생성물 표시·동의 UI 구현",
        "owner": "사업부 / 채널개발팀",
        "evidence": "사전고지 화면 증적, 약관·안내문 승인본",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L1, LifecycleStage.S5_OPERATION): {
        "activity": "고객 설명요구권·이의제기·피해구제 채널 운영",
        "owner": "소비자보호부 / 고객센터",
        "evidence": "이의제기 처리대장, 거절사유 안내 이력",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L1, LifecycleStage.S6_RETIREMENT): {
        "activity": "법정 보존의무 이행(문서·로그) 및 데이터 파기 검증",
        "owner": "준법감시부 / 정보보호팀",
        "evidence": "보존기간 관리대장, 파기확인서",
        "pre_launch_mandatory": False,
    },
    # L2: Management System & Governance
    (KFairLayer.L2, LifecycleStage.S1_PLANNING): {
        "activity": "AI 윤리위원회/위험관리위원회 심의 및 인벤토리 사전 등재",
        "owner": "AI전담조직 / 위원회 사무국",
        "evidence": "위원회 상정 안건·의결서(반대의견 포함), 인벤토리 ID",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L2, LifecycleStage.S2_DATA): {
        "activity": "데이터 거버넌스 매뉴얼 적용 및 소유권·접근권한 지정",
        "owner": "데이터거버넌스팀",
        "evidence": "데이터 계보(Lineage) 문서, 접근권한 승인표",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L2, LifecycleStage.S3_DEVELOPMENT): {
        "activity": "개발 내규 3단 체계 적용 및 형상·변경관리 대장 기록",
        "owner": "AI개발팀 / MLOps팀",
        "evidence": "모델 카드(Model Card), 변경관리 승인 기록",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L2, LifecycleStage.S4_IMPLEMENTATION): {
        "activity": "신규 서비스 운영 이관 승인(전담조직 독립 확인)",
        "owner": "AI전담조직 / IT운영팀",
        "evidence": "운영 이관 승인서, RACI 책임배분표",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L2, LifecycleStage.S5_OPERATION): {
        "activity": "정기 이사회·위원회 보고, 예외승인 관리 및 내부감사",
        "owner": "CRO실 / 내부감사부",
        "evidence": "분기 KRI 보고서, 예외승인(만료일 포함) 대장, 감사보고서",
        "pre_launch_mandatory": False,
    },
    (KFairLayer.L2, LifecycleStage.S6_RETIREMENT): {
        "activity": "폐기 의결, 인벤토리 상태 전환 및 기록 보존",
        "owner": "AI전담조직 / 위원회 사무국",
        "evidence": "폐기 의결서, 인벤토리 은퇴 이력",
        "pre_launch_mandatory": False,
    },
    # L3: Risk Process & Measurement
    (KFairLayer.L3, LifecycleStage.S1_PLANNING): {
        "activity": "위험평가 항목·배점 확정 및 ISO 42005 영향평가 착수",
        "owner": "위험관리전담조직 / 사업부",
        "evidence": "사전 승인된 배점표, 초기 위험평가 워크시트",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L3, LifecycleStage.S2_DATA): {
        "activity": "데이터 품질·대표성·결측·라벨 편향 정량 측정",
        "owner": "데이터사이언스팀 / 검증팀",
        "evidence": "데이터 품질 진단서, 집단별 분포 리포트",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L3, LifecycleStage.S3_DEVELOPMENT): {
        "activity": "성능·편향·공정성 지표 측정 및 경감조치 이행률 산정",
        "owner": "모델검증팀 / AI개발팀",
        "evidence": "독립 검증보고서, 1선·2선 캘리브레이션 기록",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L3, LifecycleStage.S4_IMPLEMENTATION): {
        "activity": "출시 전 잔여위험 확정(25/50/75 등급) 및 경감 검증",
        "owner": "위험관리전담조직",
        "evidence": "최종 위험등급 확정서, 이행률 증적 대사표",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L3, LifecycleStage.S5_OPERATION): {
        "activity": "PSI/개념 드리프트 상시 추적, 잔여위험 재평가·등급 재조정",
        "owner": "모델리스크관리팀",
        "evidence": "드리프트 모니터링 리포트, 정기/수시 재평가서",
        "pre_launch_mandatory": False,
    },
    (KFairLayer.L3, LifecycleStage.S6_RETIREMENT): {
        "activity": "최종 위험 종결 문서화 및 교훈(Lessons Learned) 환류",
        "owner": "위험관리전담조직",
        "evidence": "최종 위험 종결 보고서",
        "pre_launch_mandatory": False,
    },
    # L4: Execution Controls
    (KFairLayer.L4, LifecycleStage.S1_PLANNING): {
        "activity": "인적 개입 수준(HITL/HOTL/HIC) 및 에이전트 권한경계 설계",
        "owner": "사업부 / 보안아키텍트",
        "evidence": "인적 개입 설계서, 권한경계·한도 명세서",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L4, LifecycleStage.S2_DATA): {
        "activity": "개인정보 마스킹·가명처리·RAG 문서 수명·격리 설계",
        "owner": "정보보호팀 / 데이터엔지니어링",
        "evidence": "마스킹 검증 결과, RAG 문서 승인·격리 정책",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L4, LifecycleStage.S3_DEVELOPMENT): {
        "activity": "설명가능성(XAI/거절사유)·가드레일·적대적 방어 적용",
        "owner": "AI개발팀 / AI보안팀",
        "evidence": "XAI/거절사유 검증표, 가드레일 테스트 결과",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L4, LifecycleStage.S4_IMPLEMENTATION): {
        "activity": "긴급정지(Kill-Switch)·오버라이드·불변로그 구현 및 사전 레드티밍",
        "owner": "IT개발팀 / 정보보호팀",
        "evidence": "Kill-Switch 작동 시험 로그, 사전 레드티밍 결과서",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L4, LifecycleStage.S5_OPERATION): {
        "activity": "정기 레드티밍·이상행동 탐지·오버라이드 사유 충실도 점검",
        "owner": "보안관제팀 / 현업운영팀",
        "evidence": "레드티밍 보고서, 오버라이드·무검토 승인율 로그",
        "pre_launch_mandatory": False,
    },
    (KFairLayer.L4, LifecycleStage.S6_RETIREMENT): {
        "activity": "권한 회수·API 키 폐기·통제 해제 승인 절차",
        "owner": "IT운영팀 / 정보보호팀",
        "evidence": "권한 회수 확인서, 통제 해제 승인 기록",
        "pre_launch_mandatory": False,
    },
    # L5: Financial Stability & Third-Party
    (KFairLayer.L5, LifecycleStage.S1_PLANNING): {
        "activity": "제3자 의존·공통원인 집중도 사전평가 및 금융안정 6트리거 검토",
        "owner": "리스크관리부 / 구매·법무팀",
        "evidence": "제3자 사전실사서, 금융안정 트리거 의견서",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L5, LifecycleStage.S2_DATA): {
        "activity": "외부 데이터·오라클·임베딩 소스 공통성 및 재위탁 사슬 점검",
        "owner": "데이터팀 / 제3자관리팀",
        "evidence": "외부 데이터 공급망 목록, 재위탁 현황표",
        "pre_launch_mandatory": False,
    },
    (KFairLayer.L5, LifecycleStage.S3_DEVELOPMENT): {
        "activity": "모델 동조화·허딩 위험평가 및 AI/ML-BOM 초안 생성",
        "owner": "아키텍처팀 / 모델검증팀",
        "evidence": "AI/ML-BOM(버전 고정 포함), 동조화 검토서",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L5, LifecycleStage.S4_IMPLEMENTATION): {
        "activity": "백업모형·수동전환 경로 설계, 계약 감사권·출구특약 및 기준선 고정",
        "owner": "IT운영팀 / 법무팀",
        "evidence": "백업 전환 설계·검증기준서, 계약 특약, 운영 기준선",
        "pre_launch_mandatory": True,
    },
    (KFairLayer.L5, LifecycleStage.S5_OPERATION): {
        "activity": "공급망 KRI 모니터링, 도상·전환훈련 및 AI 인시던트 감독보고",
        "owner": "BCP팀 / CRO실",
        "evidence": "전환훈련 결과서, 사고 보고·정보공유 이력",
        "pre_launch_mandatory": False,
    },
    (KFairLayer.L5, LifecycleStage.S6_RETIREMENT): {
        "activity": "출구전략 실행, 데이터·프롬프트 반환/삭제 및 등록부·BOM 갱신",
        "owner": "구매·법무팀 / IT운영팀",
        "evidence": "출구 실행 확인서, 벤더 데이터 삭제증명서",
        "pre_launch_mandatory": False,
    },
}


def build_default_matrix(default_status: CellStatus = CellStatus.MISSING) -> list[MatrixCellInput]:
    """Generate all 30 cells of the K-FAIR 5x6 matrix."""
    cells: list[MatrixCellInput] = []
    for layer in KFairLayer:
        for stage in LifecycleStage:
            meta = MATRIX_CATALOG[(layer, stage)]
            cells.append(
                MatrixCellInput(
                    layer=layer,
                    stage=stage,
                    status=default_status,
                    owner=str(meta["owner"]),
                    evidence="" if default_status != CellStatus.READY else str(meta["evidence"]),
                )
            )
    return cells


def analyze_matrix_gaps(usecase_id: str, cells: list[MatrixCellInput]) -> MatrixGapReport:
    """Analyze 5x6 (30-cell) readiness, identify pre-launch blockers, and draft conditional approval."""
    cell_map = {(c.layer, c.stage): c for c in cells}

    grid: list[dict[str, object]] = []
    applicable = 0
    ready = 0
    partial = 0
    missing = 0
    blockers: list[dict[str, object]] = []
    post_60d: list[dict[str, object]] = []
    inferred: list[str] = []

    for layer in KFairLayer:
        for stage in LifecycleStage:
            meta = MATRIX_CATALOG[(layer, stage)]
            c = cell_map.get(
                (layer, stage),
                MatrixCellInput(layer=layer, stage=stage, status=CellStatus.MISSING),
            )
            coord = f"{layer.value}-{stage.value}"
            if c.is_inferred:
                inferred.append(coord)

            if c.status != CellStatus.NOT_APPLICABLE:
                applicable += 1
                if c.status == CellStatus.READY:
                    ready += 1
                elif c.status == CellStatus.PARTIAL:
                    partial += 1
                else:
                    missing += 1

                if c.status in (CellStatus.MISSING, CellStatus.PARTIAL):
                    gap_entry = {
                        "coord": coord,
                        "layer": layer.value,
                        "stage": stage.value,
                        "stage_label": STAGE_META[stage]["label"],
                        "status": c.status.value,
                        "activity": meta["activity"],
                        "recommended_owner": c.owner or meta["owner"],
                        "expected_evidence": meta["evidence"],
                    }
                    if bool(meta["pre_launch_mandatory"]):
                        blockers.append(gap_entry)
                    else:
                        post_60d.append(gap_entry)

            grid.append(
                {
                    "coord": coord,
                    "layer": layer.value,
                    "layer_name": LAYER_META[layer]["name_ko"],
                    "stage": stage.value,
                    "stage_label": STAGE_META[stage]["label"],
                    "status": c.status.value,
                    "pre_launch_mandatory": bool(meta["pre_launch_mandatory"]),
                    "activity": meta["activity"],
                    "owner": c.owner or meta["owner"],
                    "evidence": c.evidence,
                    "expected_evidence": meta["evidence"],
                    "is_inferred": c.is_inferred,
                }
            )

    readiness_pct = round((ready + 0.5 * partial) / applicable * 100.0, 1) if applicable else 100.0

    if len(blockers) == 0 and len(post_60d) == 0:
        recommendation = "승인 권고 (Approve): 30개 셀 기준 공백 없음."
        draft = [
            f"의결 주문 1: {usecase_id}의 출시를 승인한다.",
            "의결 주문 2: 운영 단계 정기 모니터링 및 12개월 주기 재평가를 수행한다.",
        ]
    elif len(blockers) <= 3:
        blocker_coords = ", ".join(str(b["coord"]) for b in blockers)
        post_coords = ", ".join(str(p["coord"]) for p in post_60d) or "없음"
        recommendation = (
            f"조건부 승인 권고 (Conditional Approval): 출시 전 필수 보완 {len(blockers)}건({blocker_coords}) 완료 조건부 승인."
        )
        draft = [
            f"의결 주문 1: 출시 전 필수 공백 {len(blockers)}개 셀({blocker_coords})의 증적 보완 및 전담조직 확인을 선행 조건으로 출시를 승인한다.",
            f"의결 주문 2: 후속 공백 {len(post_60d)}개 셀({post_coords})은 출시 후 60일 이내 보완 계획을 제출하고 차기 위원회에 이행 결과를 보고한다.",
            "의결 주문 3: 기한 내 미이행 시 신규 가입·자동실행을 일시 중지(Kill-Switch)한다.",
        ]
    else:
        blocker_coords = ", ".join(str(b["coord"]) for b in blockers[:6])
        recommendation = (
            f"심의 보류 권고 (Defer / Hold): 출시 전 필수 공백이 {len(blockers)}건({blocker_coords} 등)으로 과다하여 보완 후 재상정 필요."
        )
        draft = [
            f"의결 주문 1: {usecase_id}의 출시 심의를 보류한다(출시 전 필수 공백 {len(blockers)}건).",
            f"의결 주문 2: 사업부 및 전담조직은 필수 공백({blocker_coords} 등)을 해소하고 2선 검증을 완료한 뒤 차기 위원회에 재상정한다.",
            "의결 주문 3: 추정(Inferred) 표기 셀은 기획·개발부서 합동 확인회의를 거쳐 확정한다.",
        ]

    return MatrixGapReport(
        usecase_id=usecase_id,
        total_cells=30,
        applicable_cells=applicable,
        ready_cells=ready,
        partial_cells=partial,
        missing_cells=missing,
        readiness_pct=readiness_pct,
        pre_launch_blockers=blockers,
        post_launch_60d_items=post_60d,
        inferred_cells=inferred,
        recommendation=recommendation,
        committee_resolution_draft=draft,
        grid=grid,
    )


def get_temple_structure() -> dict[str, object]:
    """Return the K-FAIR 'AI Risk Temple' visual & diagnostic specification."""
    return {
        "capstone": "신뢰받는 AI 금융 · 금융안정 (Trusted Financial AI & Stability)",
        "build_order": "Bottom-Up (초석 L1 → 기단 L2 → 기둥 L3 → 통제 띠 L4 → 지붕 L5)",
        "audit_order": "Top-Down (지붕 L5 이상징후 → 통제 L4 → 측정 L3 → 책임 L2 → 가치·법규 L1)",
        "ground_axis": [STAGE_META[s]["label"] for s in LifecycleStage],
        "layers": [
            {
                "layer": layer.value,
                **LAYER_META[layer],
            }
            for layer in [
                KFairLayer.L5,
                KFairLayer.L4,
                KFairLayer.L3,
                KFairLayer.L2,
                KFairLayer.L1,
            ]
        ],
    }
