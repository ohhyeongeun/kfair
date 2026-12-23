"""K-FAIR Chapter 28 Maturity Diagnosis, 18-Month Roadmap & Board 12-KRI Briefing Pack."""

from __future__ import annotations

from kfair.models import KFairLayer, MaturityInput, MaturityReport

MATURITY_LEVELS: dict[int, dict[str, str]] = {
    1: {
        "name": "Level 1: 임시적 (Ad-hoc)",
        "criteria": "인벤토리 부재, 섀도우 AI 존재, 부서별 자체 판단 도입",
    },
    2: {
        "name": "Level 2: 인지 (Aware)",
        "criteria": "인벤토리·내규 초안 존재하나 위험평가가 일부 서비스에만 적용(회색지대 다수)",
    },
    3: {
        "name": "Level 3: 정착 (Established)",
        "criteria": "전 서비스 위험평가·등급화, 위원회·전담조직 가동, 부결·조건부 승인 실적 존재",
    },
    4: {
        "name": "Level 4: 검증 (Verified)",
        "criteria": "통제 로그 검증 체계(무검토 승인율·오버라이드 충실도·백업 3요건·레드티밍 지표 관리)",
    },
    5: {
        "name": "Level 5: 최적화 (Optimizing)",
        "criteria": "지표가 실제 의사결정을 바꾼 이력, 재평가 트리거 자동화, 훈련·감사 발견의 설계 환류",
    },
}

BOARD_12_KRIS: list[dict[str, str]] = [
    # L1 & L2 (3 KRIs)
    {
        "kri_id": "KRI-01",
        "layer": "L1/L2",
        "name": "미등록(섀도우) AI 적발 건수",
        "threshold": "0건 지향 (분기 1건 이상 경보)",
        "board_question": "인벤토리 바깥에서 운영 중인 AI를 어떻게 탐지하고 있으며, 적발 시 중단 권한이 작동하는가?",
    },
    {
        "kri_id": "KRI-02",
        "layer": "L1/L2",
        "name": "고영향 AI 법정 책무 이행률",
        "threshold": "100% (미달 시 즉시 출시 보류)",
        "board_question": "고영향 판정 서비스 중 업권법 갈음 증적이 누락되거나 기한이 임박한 건은 없는가?",
    },
    {
        "kri_id": "KRI-03",
        "layer": "L2",
        "name": "위원회 부결 및 조건부 승인 비율",
        "threshold": "0% 지속 시 형식화(고무도장) 경보",
        "board_question": "위원회가 실제로 '아니오'라고 말할 수 있는가? 조건부 승인의 후속 기한은 지켜졌는가?",
    },
    # L3 (3 KRIs)
    {
        "kri_id": "KRI-04",
        "layer": "L3",
        "name": "1선 vs 2선 평가자 간 점수 편차 추세",
        "threshold": "평균 편차 10점 초과 또는 등급 불일치율 > 15%",
        "board_question": "사업부와 전담조직의 점수 격차가 문항 해석 때문인가, 이행률 인정기준 미비 때문인가?",
    },
    {
        "kri_id": "KRI-05",
        "layer": "L3",
        "name": "고위험·초고위험 서비스 비중 및 증감",
        "threshold": "전분기 대비 급증 또는 미검증 고위험 > 0건",
        "board_question": "새로 고위험으로 분류된 서비스에 독립 검증과 예산·인력이 비례해 배분되었는가?",
    },
    {
        "kri_id": "KRI-06",
        "layer": "L3",
        "name": "재평가 시효(12개월) 초과·드리프트 경보 미조치 건수",
        "threshold": "고위험 0건",
        "board_question": "성능이 저하된 '좀비 모델'이 재평가 없이 고객 거래에 계속 쓰이고 있지는 않은가?",
    },
    # L4 (3 KRIs)
    {
        "kri_id": "KRI-07",
        "layer": "L4",
        "name": "HITL 무검토 승인율 (Rubber-Stamping Rate)",
        "threshold": "임계 시간 미만 일괄 승인 > 5% 경보",
        "board_question": "인간 개입이 형식적 클릭에 그치고 있지 않은가? 심사 인력의 처리 용량은 적정한가?",
    },
    {
        "kri_id": "KRI-08",
        "layer": "L4",
        "name": "오버라이드 사유 충실도 및 예외 승인 만료 관리",
        "threshold": "사유 미기재/형식 기재 > 2% 또는 만료 초과 예외 > 0건",
        "board_question": "사람이 AI 판단을 뒤집었을 때 그 근거가 사후 감사 가능한 수준으로 남는가?",
    },
    {
        "kri_id": "KRI-09",
        "layer": "L4",
        "name": "레드티밍·보안 취약점 중대 발견 및 미종결 CAPA",
        "threshold": "중대 취약점 미종결 0건",
        "board_question": "생성형·에이전트 AI의 프롬프트 인젝션과 권한 우회 시험에서 발견된 결함이 닫혔는가?",
    },
    # L5 (3 KRIs)
    {
        "kri_id": "KRI-10",
        "layer": "L5",
        "name": "단일 공급자·공통 모델 계열 중요 서비스 집중도",
        "threshold": "이사회 위험선호도 한도 초과(예: > 40%) 경보",
        "board_question": "어느 한 파운데이션 모델이나 클라우드가 오전 9시에 멈추면 어떤 고객·업무가 동시에 서는가?",
    },
    {
        "kri_id": "KRI-11",
        "layer": "L5",
        "name": "백업모형 3요건(보유·훈련·검증기준) 충족률",
        "threshold": "고위험 중요 서비스 100%",
        "board_question": "오늘 당장 백업으로 전환했을 때 우리가 신뢰할 수 있는 최소 서비스 수준은 검증되었는가?",
    },
    {
        "kri_id": "KRI-12",
        "layer": "L5",
        "name": "AI 인시던트·근접사고 보고 건수 및 봉쇄·보고 소요시간",
        "threshold": "중대 사고 보고 지연 0건 (근접사고 0건 지속 시 미신고 문화 점검)",
        "board_question": "지난 분기에 나쁜 소식(빨간불)이 지체 없이 이 테이블까지 올라왔는가?",
    },
]


def evaluate_maturity(inp: MaturityInput) -> MaturityReport:
    """Evaluate L1-L5 maturity using the Evidence-Gated & Weakest-Link (min) rules."""
    layer_map = {item.layer: item for item in inp.layers}

    layer_results: list[dict[str, object]] = []
    evidence_warnings: list[str] = []
    verified_levels: list[tuple[KFairLayer, int]] = []

    for layer in KFairLayer:
        entry = layer_map.get(layer)
        claimed = entry.claimed_level if entry else 1
        evidences = [e.strip() for e in (entry.evidences if entry else []) if e.strip()]

        # Evidence-gating rule: No evidence-free self-assessment!
        # Level >= 3 requires >= 2 concrete evidences; Level 2 requires >= 1 evidence.
        if claimed >= 4 and len(evidences) < 3:
            verified = min(claimed, 2 if len(evidences) >= 1 else 1)
            evidence_warnings.append(
                f"[{layer.value}] Level {claimed} 주장 대비 작동 증거(로그·실적)가 {len(evidences)}건으로 부족하여 Level {verified}로 하향 판정(증거 부채)."
            )
        elif claimed == 3 and len(evidences) < 2:
            verified = 2 if len(evidences) >= 1 else 1
            evidence_warnings.append(
                f"[{layer.value}] Level 3 주장 대비 위원회·평가 실적 증적이 부족({len(evidences)}건)하여 Level {verified}로 하향 판정(증거 부채)."
            )
        elif claimed == 2 and len(evidences) < 1:
            verified = 1
            evidence_warnings.append(
                f"[{layer.value}] Level 2 주장 대비 최소 문서 증적 부재로 Level 1로 하향 판정."
            )
        else:
            verified = claimed

        verified_levels.append((layer, verified))
        layer_results.append(
            {
                "layer": layer.value,
                "claimed_level": claimed,
                "verified_level": verified,
                "level_name": MATURITY_LEVELS[verified]["name"],
                "evidence_count": len(evidences),
                "evidences": evidences,
                "downgraded": verified < claimed,
            }
        )

    # Weakest-Link Rule: Effective Maturity = min(L1..L5)
    effective_level = min(lvl for _, lvl in verified_levels)
    weakest_layers = [layer.value for layer, lvl in verified_levels if lvl == effective_level]

    # 18-Month 4-Phase Temple-Order Roadmap
    roadmap = [
        {
            "phase": "Phase 1 · 1분기 (0~3개월)",
            "theme": "보이게 하라 (Make Visible)",
            "temple_layers": ["L1", "L2", "L5(장부)"],
            "milestones": [
                "전사 AI 유스케이스 인벤토리 전수 조사 및 섀도우 AI 식별",
                "K-FAIR 5×6 공백 셀 지도 작성 및 제3자 서비스 등록부 착수",
                "AI 윤리위원회·독립 전담조직의 정지·보류 권한을 내규에 명문화",
            ],
            "board_checkpoint": "전사 AI 인벤토리 100% 등록 및 전담조직 정지·보류 권한 의결 확인",
        },
        {
            "phase": "Phase 2 · 2~3분기 (4~9개월)",
            "theme": "측정할 수 있게 하라 (Make Measurable)",
            "temple_layers": ["L3", "L4(필수)"],
            "milestones": [
                "4개 정량 원칙(100점) 채점기준서 및 경감 이행률 인정기준서 위원회 승인",
                "전 서비스 위험평가 1회전 완료 및 고영향·고위험 서비스 필수 통제(HITL·오버라이드·Kill-Switch) 이행",
                "1선 사업부 vs 2선 전담조직 첫 캘리브레이션 세션 실시",
            ],
            "board_checkpoint": "고위험·고영향 서비스 목록 확정 및 첫 캘리브레이션 편차 보고서 접수",
        },
        {
            "phase": "Phase 3 · 4~5분기 (10~15개월)",
            "theme": "검증하게 하라 (Make Verifiable)",
            "temple_layers": ["L4(로그)", "L5(복원력)"],
            "milestones": [
                "AI/ML-BOM 구축 및 운영 기준선 3장부 대사 자동화",
                "백업모형 전환훈련·검증기준 수립 및 자체 운영복원력 도상훈련 1회 실시",
                "통제 로그 지표화(무검토 승인율·오버라이드 충실도·레드티밍) 및 이사회 12-KRI 대시보드 가동",
            ],
            "board_checkpoint": "도상훈련 발견사항 시정결과 및 이사회 KRI 분기 정례 보고 개시",
        },
        {
            "phase": "Phase 4 · 6분기 (16~18개월)",
            "theme": "순환하게 하라 (Make Cyclical)",
            "temple_layers": ["L1~L5 전 계층"],
            "milestones": [
                "K-FAIR 성숙도 재진단 및 최저 계층 끌어올리기 검증",
                "도상훈련·내부감사 발견사항의 내규·설계 개정 환류 및 재평가 트리거 자동화",
                "필요 시 ISO/IEC 42001(AIMS) 인증 착수 및 K-FAIR 크로스워크 증적 연계",
            ],
            "board_checkpoint": "실효 성숙도 등급 상향 확인 및 차기 연도 위험선호도·한도 갱신",
        },
    ]

    if inp.include_agentic_extension:
        roadmap[-1]["milestones"].append(
            "[에이전트 확장] 자율 AI 에이전트 권한경계·위임 한도·불변 실행 로그·비가역 HITL 관문 재설계 및 시범 검증"
        )

    weakest_str = ", ".join(weakest_layers)
    board_3slide = [
        {
            "slide": 1,
            "title": "위치 (Position) — K-FAIR 계층별 성숙도 진단",
            "key_message": f"{inp.organization_name}의 실효 성숙도는 {MATURITY_LEVELS[effective_level]['name']} (최저 계층: {weakest_str})",
            "bullets": [
                "계층별 검증 등급: " + ", ".join(f"{r['layer']}=Lv.{r['verified_level']}" for r in layer_results),
                f"증거 부채(하향 조정) 건수: {len(evidence_warnings)}건 — 선언이 아닌 작동 로그 기준 판정",
                f"최우선 보강 대상: 신전 구조상 가장 취약한 {weakest_str} 계층 우선 보강",
            ],
        },
        {
            "slide": 2,
            "title": "경로 (Path) — 18개월 4단계 구축 로드맵",
            "key_message": "신전 구축 순서(보이게 → 측정하게 → 검증하게 → 순환하게)에 따른 분기별 이사회 확인 지점",
            "bullets": [f"{p['phase']} ({p['theme']}): {p['board_checkpoint']}" for p in roadmap],
        },
        {
            "slide": 3,
            "title": "요청 (Decision) — 이사회 의결 요청사항",
            "key_message": "이사회가 승인하는 것은 단순 예산이 아니라 '나쁜 소식이 지연 없이 도달하는 경로'입니다.",
            "bullets": [
                "의결 1 (권한): 독립 AI 전담조직 및 위원회의 서비스 출시 보류·중단(Kill-Switch) 권한 부여",
                "의결 2 (자원): 18개월 로드맵 이행 예산 및 융합 전문인력(통계·보안·법규) 내부 양성 트랙 승인",
                "의결 3 (보고 경로): 계층당 2~3개 총 12개 KRI 대시보드의 분기 정례 이사회 보고 신설",
            ],
        },
    ]

    return MaturityReport(
        organization_name=inp.organization_name,
        layer_results=layer_results,
        effective_level=effective_level,
        effective_level_name=MATURITY_LEVELS[effective_level]["name"],
        weakest_layers=weakest_layers,
        evidence_debt_warnings=evidence_warnings,
        roadmap_18m=roadmap,
        board_kris=BOARD_12_KRIS,
        board_3slide_pack=board_3slide,
    )
