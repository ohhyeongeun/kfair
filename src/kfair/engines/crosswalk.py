"""Bidirectional Multi-Framework Crosswalk Engine (FSC 7 Principles <-> Global Standards)."""

from __future__ import annotations

CROSSWALK_ROWS: list[dict[str, object]] = [
    {
        "id": "CW-1",
        "fsc_principle_ko": "거버넌스 (Governance)",
        "kfair_layers": ["L2"],
        "korea_ai_basic_act": "제34조 위험관리체계, 사업자 지위 판별 및 책임자 지정",
        "fss_ai_rmf": "이사회 감독, AI 윤리위원회, 독립 전담조직, 내규 3단 체계, 전사 인벤토리",
        "nist_ai_rmf": "GOVERN 1~6 (정책·책임·문화·제3자 거버넌스)",
        "iso_standards": "ISO/IEC 42001 제4~10장 (PDCA 전체, AIMS)",
        "oecd_principles": "책무성 (Accountability)",
        "eu_ai_act": "Art. 9 (RMS), Art. 17 (QMS), Art. 26 (Deployer Duties)",
        "fsb_bis_imf": "BIS 감독기대 · 이사회 최종 책임, BCBS 제3자 원칙",
        "fed_sr_26_2": "거버넌스·중대성 기반 인벤토리 층화·실효적 도전(Effective Challenge)",
        "unified_evidence": [
            "AI 위험관리규정(내규 3단 체계)",
            "AI 윤리위원회 의결서(반대의견 포함)",
            "전사 AI 인벤토리 및 RACI",
        ],
        "global_gap_note": "가장 정합성이 높은 영역. 단일 내규와 위원회 의결 체계로 국내외 요구 동시 충족 가능.",
    },
    {
        "id": "CW-2",
        "fsc_principle_ko": "합법성 (Legality)",
        "kfair_layers": ["L1", "L3"],
        "korea_ai_basic_act": "제2조 고영향 AI 판정, 제5조 타법률 관계(업권법 우선)",
        "fss_ai_rmf": "법령 준수성 점검, 100점 위험평가 합법성(20점: 금소법8/기본법4/데이터법4/업권법4)",
        "nist_ai_rmf": "GOVERN 1.1, MAP 1 (법규·규제 맥락 식별)",
        "iso_standards": "ISO/IEC 42001 제4.2절 (이해관계자 법적 요구사항)",
        "oecd_principles": "법치·인권·민주적 가치 (Rule of Law & Human Rights)",
        "eu_ai_act": "Art. 5 (Prohibited AI), Art. 6 & Annex III (High-Risk Classification)",
        "fsb_bis_imf": "각국 규제 지형 정합성 및 역외적용 대응",
        "fed_sr_26_2": "규제 보고 연계 모델의 법적·감독 요건 준수",
        "unified_evidence": [
            "법령 중첩 매핑표(기본법·신용정보법·금소법·업권법)",
            "고영향 AI 2단계 판정서",
            "사업자 지위 판별서",
        ],
        "global_gap_note": "한국 특유의 업권법 갈음 특칙(신용정보법·금소법 경로 이행) 문서화 필수.",
    },
    {
        "id": "CW-3",
        "fsc_principle_ko": "보조수단성 (Human Agency / Auxiliary Principle)",
        "kfair_layers": ["L4"],
        "korea_ai_basic_act": "제34조 제1항 제4호 사람의 관리·감독(Human Oversight)",
        "fss_ai_rmf": "인적 개입 스펙트럼(HITL/HOTL/HIC), 오버라이드, 긴급정지(Kill-Switch), 백업모형",
        "nist_ai_rmf": "MANAGE 2~4 (위험 처리·인간 개입·비상 정지)",
        "iso_standards": "ISO/IEC 23894 위험 처리(Treatment), 42001 Annex A.9",
        "oecd_principles": "인간 중심 가치와 공정성 (Human-Centered Values)",
        "eu_ai_act": "Art. 14 (Human Oversight — Stop Button & Override)",
        "fsb_bis_imf": "IMF: 자동화 편향 방지 및 인간 판단 보완 필요",
        "fed_sr_26_2": "자동화 검증과 고위험 인간 판단 경계 설정",
        "unified_evidence": [
            "HITL 검토·승인·반려 시간 로그",
            "오버라이드 사유 충실도 점검 기록",
            "Kill-Switch 작동 시험 로그",
        ],
        "global_gap_note": "버튼 존재(선언)가 아니라 무검토 승인율·오버라이드 사유 로그로 실효성 입증 필요.",
    },
    {
        "id": "CW-4",
        "fsc_principle_ko": "신뢰성 (Reliability)",
        "kfair_layers": ["L3", "L4"],
        "korea_ai_basic_act": "제34조 안전성·신뢰성 확보 및 설명 방안",
        "fss_ai_rmf": "100점 위험평가 신뢰성(30점: 품질6/편향6/공정성6/설명6/성능6), 독립 검증",
        "nist_ai_rmf": "MEASURE 2 (신뢰할 수 있는 AI 7대 특성 측정·평가)",
        "iso_standards": "ISO/IEC 23894 위험 분석·평가, ISO/IEC 42001 Annex A.6",
        "oecd_principles": "투명성·설명가능성 (Transparency & Explainability)",
        "eu_ai_act": "Art. 10 (Data Governance), Art. 13 (Transparency), Art. 15 (Accuracy)",
        "fsb_bis_imf": "FSB: 모델 리스크·데이터 품질·블랙박스 설명 한계",
        "fed_sr_26_2": "상시 모니터링(PSI/개념 드리프트), 계보(Lineage), 독립 재수행",
        "unified_evidence": [
            "모델 카드 및 독립 검증보고서",
            "편향·공정성·대리변수 테스트 결과",
            "XAI/거절사유 대조표 및 드리프트 리포트",
        ],
        "global_gap_note": "NIST MEASURE가 비워 둔 정량 배점 눈금을 K-FAIR 100점 체계로 구체화.",
    },
    {
        "id": "CW-5",
        "fsc_principle_ko": "금융안정성 (Financial Stability)",
        "kfair_layers": ["L5"],
        "korea_ai_basic_act": "직접 조항 제한적 (금융당국 고유 감독 영역으로 보완)",
        "fss_ai_rmf": "정성 트리거(점수 무관 출시 재검토), 제3자 등록부·AI/ML-BOM, 운영복원력·감독보고",
        "nist_ai_rmf": "직접 대응 없음 (MAP 5 사회적 영향 특성화가 부분 근사)",
        "iso_standards": "ISO/IEC 42001 영향평가 + ISO/IEC 42005 (개별 시스템 중심)",
        "oecd_principles": "직접 대응 항목 없음 (범용 AI 원칙의 구조적 공백)",
        "eu_ai_act": "Art. 51~55 (GPAI Systemic Risk — 모델 공급자 중심)",
        "fsb_bis_imf": "FSB 4대 취약점 (제3자 집중·시장 동조화·사이버·모델) — 유일한 완전 대응",
        "fed_sr_26_2": "중대성·노출(Exposure) 연동 감시 및 시스템 연계 사슬 추적",
        "unified_evidence": [
            "제3자 등록부 + AI/ML-BOM + 운영 기준선 3장부 대사표",
            "금융안정 6트리거 의견서",
            "백업 전환 도상훈련 및 감독 보고 이력",
        ],
        "global_gap_note": "[핵심 공백] 범용 표준(OECD/NIST/ISO)이 다루지 못하는 '시스템들의 시스템' 리스크를 K-FAIR L5가 보완.",
    },
    {
        "id": "CW-6",
        "fsc_principle_ko": "신의성실 (Good Faith & Consumer Protection)",
        "kfair_layers": ["L1", "L3"],
        "korea_ai_basic_act": "제31조 투명성(사전고지), 제34조 이용자 보호 방안",
        "fss_ai_rmf": "100점 위험평가 신의성실(20점: 계약권리6/책임투명성6/소비자보호8)",
        "nist_ai_rmf": "MAP 3 (편익·비용), MEASURE 3 (위험 추적 및 이해관계자 피드백)",
        "iso_standards": "ISO/IEC 42001 Annex A.8 (이용자 정보 제공), ISO/IEC 42005 영향평가",
        "oecd_principles": "포용적 성장·지속가능성·복지 (Inclusive Growth & Well-being)",
        "eu_ai_act": "Art. 50 (Transparency Obligations), Art. 86 (Right to Explanation)",
        "fsb_bis_imf": "IMF: 내재 편향·소비자 착취 위험 / 미 SEC PDA 이해상충 규율",
        "fed_sr_26_2": "용도(Use) 및 고객 영향 중대성 기반 통제 차등",
        "unified_evidence": [
            "고객 사전고지·설명서 및 동의 기록",
            "이해상충·과장표시(AI 워싱) 점검표",
            "민원·이의제기·보상 처리 이력",
        ],
        "global_gap_note": "금융소비자보호법·수탁자 의무(Fiduciary Duty)와 직접 연결되어 국내 감독 핵심 점검 영역.",
    },
    {
        "id": "CW-7",
        "fsc_principle_ko": "보안성 (Security & Privacy)",
        "kfair_layers": ["L4", "L5"],
        "korea_ai_basic_act": "제34조 안전성 확보 조치 및 사고 대응",
        "fss_ai_rmf": "100점 위험평가 보안성(30점: 보안8/안정성8/위탁관리8/프라이버시6), 금융보안원 AI 보안 안내서",
        "nist_ai_rmf": "MEASURE 2.7 (보안·복원력), NIST AI 600-1 (GenAI 12 Risks)",
        "iso_standards": "ISO/IEC 27001 연계 + ISO/IEC 42001 Annex A.7/A.10",
        "oecd_principles": "견고성·보안·안전 (Robustness, Security & Safety)",
        "eu_ai_act": "Art. 15 (Cybersecurity, Robustness against Prompt Injection & Poisoning)",
        "fsb_bis_imf": "FSB: 사이버 취약점 및 운영복원력(Operational Resilience)",
        "fed_sr_26_2": "외부 모델·벤더 변경 관리 및 보안 통제",
        "unified_evidence": [
            "프롬프트 인젝션·탈옥·데이터 오염 레드티밍 보고서",
            "에이전트 최소권한·불변로그 점검표",
            "비학습·비보유 계약 조항 및 개인정보 마스킹 증적",
        ],
        "global_gap_note": "생성형·에이전트 AI 도입으로 공격면이 모델·RAG·도구호출·공급망 전체로 확장됨.",
    },
]


def get_crosswalk() -> list[dict[str, object]]:
    """Return the complete K-FAIR multi-framework crosswalk table."""
    return CROSSWALK_ROWS


def query_crosswalk(query: str) -> list[dict[str, object]]:
    """Bidirectional search across any framework term (e.g., 'MEASURE 2', '42001', 'FSB', '금융안정')."""
    q = query.strip().lower()
    if not q:
        return CROSSWALK_ROWS

    matched: list[dict[str, object]] = []
    for row in CROSSWALK_ROWS:
        haystack = " ".join(
            str(v) if not isinstance(v, list) else " ".join(str(x) for x in v)
            for v in row.values()
        ).lower()
        if q in haystack:
            matched.append(row)
    return matched
