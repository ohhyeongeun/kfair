//! Bidirectional Multi-Framework Crosswalk Engine (FSC 7 Principles <-> Global Standards).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrosswalkRow {
    pub id: String,
    pub fsc_principle_ko: String,
    pub kfair_layers: Vec<String>,
    pub korea_ai_basic_act: String,
    pub fss_ai_rmf: String,
    pub nist_ai_rmf: String,
    pub iso_standards: String,
    pub oecd_principles: String,
    pub eu_ai_act: String,
    pub fsb_bis_imf: String,
    pub fed_sr_26_2: String,
    pub unified_evidence: Vec<String>,
    pub global_gap_note: String,
}

/// Return the complete K-FAIR multi-framework crosswalk table.
pub fn get_crosswalk() -> Vec<CrosswalkRow> {
    vec![
        CrosswalkRow {
            id: "CW-1".into(),
            fsc_principle_ko: "거버넌스 (Governance)".into(),
            kfair_layers: vec!["L2".into()],
            korea_ai_basic_act: "제34조 위험관리체계, 사업자 지위 판별 및 책임자 지정".into(),
            fss_ai_rmf: "이사회 감독, AI 윤리위원회, 독립 전담조직, 내규 3단 체계, 전사 인벤토리".into(),
            nist_ai_rmf: "GOVERN 1~6 (정책·책임·문화·제3자 거버넌스)".into(),
            iso_standards: "ISO/IEC 42001 제4~10장 (PDCA 전체, AIMS)".into(),
            oecd_principles: "책무성 (Accountability)".into(),
            eu_ai_act: "Art. 9 (RMS), Art. 17 (QMS), Art. 26 (Deployer Duties)".into(),
            fsb_bis_imf: "BIS 감독기대 · 이사회 최종 책임, BCBS 제3자 원칙".into(),
            fed_sr_26_2: "거버넌스·중대성 기반 인벤토리 층화·실효적 도전(Effective Challenge)".into(),
            unified_evidence: vec![
                "AI 위험관리규정(내규 3단 체계)".into(),
                "AI 윤리위원회 의결서(반대의견 포함)".into(),
                "전사 AI 인벤토리 및 RACI".into(),
            ],
            global_gap_note: "가장 정합성이 높은 영역. 단일 내규와 위원회 의결 체계로 국내외 요구 동시 충족 가능.".into(),
        },
        CrosswalkRow {
            id: "CW-2".into(),
            fsc_principle_ko: "합법성 (Legality)".into(),
            kfair_layers: vec!["L1".into(), "L3".into()],
            korea_ai_basic_act: "제2조 고영향 AI 판정, 제5조 타법률 관계(업권법 우선)".into(),
            fss_ai_rmf: "법령 준수성 점검, 100점 위험평가 합법성(20점: 금소법8/기본법4/데이터법4/업권법4)".into(),
            nist_ai_rmf: "GOVERN 1.1, MAP 1 (법규·규제 맥락 식별)".into(),
            iso_standards: "ISO/IEC 42001 제4.2절 (이해관계자 법적 요구사항)".into(),
            oecd_principles: "법치·인권·민주적 가치 (Rule of Law & Human Rights)".into(),
            eu_ai_act: "Art. 5 (Prohibited AI), Art. 6 & Annex III (High-Risk Classification)".into(),
            fsb_bis_imf: "각국 규제 지형 정합성 및 역외적용 대응".into(),
            fed_sr_26_2: "규제 보고 연계 모델의 법적·감독 요건 준수".into(),
            unified_evidence: vec![
                "법령 중첩 매핑표(기본법·신용정보법·금소법·업권법)".into(),
                "고영향 AI 2단계 판정서".into(),
                "사업자 지위 판별서".into(),
            ],
            global_gap_note: "한국 특유의 업권법 갈음 특칙(신용정보법·금소법 경로 이행) 문서화 필수.".into(),
        },
        CrosswalkRow {
            id: "CW-3".into(),
            fsc_principle_ko: "보조수단성 (Human Agency / Auxiliary Principle)".into(),
            kfair_layers: vec!["L4".into()],
            korea_ai_basic_act: "제34조 제1항 제4호 사람의 관리·감독(Human Oversight)".into(),
            fss_ai_rmf: "인적 개입 스펙트럼(HITL/HOTL/HIC), 오버라이드, 긴급정지(Kill-Switch), 백업모형".into(),
            nist_ai_rmf: "MANAGE 2~4 (위험 처리·인간 개입·비상 정지)".into(),
            iso_standards: "ISO/IEC 23894 위험 처리(Treatment), 42001 Annex A.9".into(),
            oecd_principles: "인간 중심 가치와 공정성 (Human-Centered Values)".into(),
            eu_ai_act: "Art. 14 (Human Oversight — Stop Button & Override)".into(),
            fsb_bis_imf: "IMF: 자동화 편향 방지 및 인간 판단 보완 필요".into(),
            fed_sr_26_2: "자동화 검증과 고위험 인간 판단 경계 설정".into(),
            unified_evidence: vec![
                "HITL 검토·승인·반려 시간 로그".into(),
                "오버라이드 사유 충실도 점검 기록".into(),
                "Kill-Switch 작동 시험 로그".into(),
            ],
            global_gap_note: "버튼 존재(선언)가 아니라 무검토 승인율·오버라이드 사유 로그로 실효성 입증 필요.".into(),
        },
        CrosswalkRow {
            id: "CW-4".into(),
            fsc_principle_ko: "신뢰성 (Reliability)".into(),
            kfair_layers: vec!["L3".into(), "L4".into()],
            korea_ai_basic_act: "제34조 안전성·신뢰성 확보 및 설명 방안".into(),
            fss_ai_rmf: "100점 위험평가 신뢰성(30점: 품질6/편향6/공정성6/설명6/성능6), 독립 검증".into(),
            nist_ai_rmf: "MEASURE 2 (신뢰할 수 있는 AI 7대 특성 측정·평가)".into(),
            iso_standards: "ISO/IEC 23894 위험 분석·평가, ISO/IEC 42001 Annex A.6".into(),
            oecd_principles: "투명성·설명가능성 (Transparency & Explainability)".into(),
            eu_ai_act: "Art. 10 (Data Governance), Art. 13 (Transparency), Art. 15 (Accuracy)".into(),
            fsb_bis_imf: "FSB: 모델 리스크·데이터 품질·블랙박스 설명 한계".into(),
            fed_sr_26_2: "상시 모니터링(PSI/개념 드리프트), 계보(Lineage), 독립 재수행".into(),
            unified_evidence: vec![
                "모델 카드 및 독립 검증보고서".into(),
                "편향·공정성·대리변수 테스트 결과".into(),
                "XAI/거절사유 대조표 및 드리프트 리포트".into(),
            ],
            global_gap_note: "NIST MEASURE가 비워 둔 정량 배점 눈금을 K-FAIR 100점 체계로 구체화.".into(),
        },
        CrosswalkRow {
            id: "CW-5".into(),
            fsc_principle_ko: "금융안정성 (Financial Stability)".into(),
            kfair_layers: vec!["L5".into()],
            korea_ai_basic_act: "직접 조항 제한적 (금융당국 고유 감독 영역으로 보완)".into(),
            fss_ai_rmf: "정성 트리거(점수 무관 출시 재검토), 제3자 등록부·AI/ML-BOM, 운영복원력·감독보고".into(),
            nist_ai_rmf: "직접 대응 없음 (MAP 5 사회적 영향 특성화가 부분 근사)".into(),
            iso_standards: "ISO/IEC 42001 영향평가 + ISO/IEC 42005 (개별 시스템 중심)".into(),
            oecd_principles: "직접 대응 항목 없음 (범용 AI 원칙의 구조적 공백)".into(),
            eu_ai_act: "Art. 51~55 (GPAI Systemic Risk — 모델 공급자 중심)".into(),
            fsb_bis_imf: "FSB 4대 취약점 (제3자 집중·시장 동조화·사이버·모델) — 유일한 완전 대응".into(),
            fed_sr_26_2: "중대성·노출(Exposure) 연동 감시 및 시스템 연계 사슬 추적".into(),
            unified_evidence: vec![
                "제3자 등록부 + AI/ML-BOM + 운영 기준선 3장부 대사표".into(),
                "금융안정 6트리거 의견서".into(),
                "백업 전환 도상훈련 및 감독 보고 이력".into(),
            ],
            global_gap_note: "[핵심 공백] 범용 표준(OECD/NIST/ISO)이 다루지 못하는 '시스템들의 시스템' 리스크를 K-FAIR L5가 보완.".into(),
        },
        CrosswalkRow {
            id: "CW-6".into(),
            fsc_principle_ko: "신의성실 (Good Faith & Consumer Protection)".into(),
            kfair_layers: vec!["L1".into(), "L3".into()],
            korea_ai_basic_act: "제31조 투명성(사전고지), 제34조 이용자 보호 방안".into(),
            fss_ai_rmf: "100점 위험평가 신의성실(20점: 계약권리6/책임투명성6/소비자보호8)".into(),
            nist_ai_rmf: "MAP 3 (편익·비용), MEASURE 3 (위험 추적 및 이해관계자 피드백)".into(),
            iso_standards: "ISO/IEC 42001 Annex A.8 (이용자 정보 제공), ISO/IEC 42005 영향평가".into(),
            oecd_principles: "포용적 성장·지속가능성·복지 (Inclusive Growth & Well-being)".into(),
            eu_ai_act: "Art. 50 (Transparency Obligations), Art. 86 (Right to Explanation)".into(),
            fsb_bis_imf: "IMF: 내재 편향·소비자 착취 위험 / 미 SEC PDA 이해상충 규율".into(),
            fed_sr_26_2: "용도(Use) 및 고객 영향 중대성 기반 통제 차등".into(),
            unified_evidence: vec![
                "고객 사전고지·설명서 및 동의 기록".into(),
                "이해상충·과장표시(AI 워싱) 점검표".into(),
                "민원·이의제기·보상 처리 이력".into(),
            ],
            global_gap_note: "금융소비자보호법·수탁자 의무(Fiduciary Duty)와 직접 연결되어 국내 감독 핵심 점검 영역.".into(),
        },
        CrosswalkRow {
            id: "CW-7".into(),
            fsc_principle_ko: "보안성 (Security & Privacy)".into(),
            kfair_layers: vec!["L4".into(), "L5".into()],
            korea_ai_basic_act: "제34조 안전성 확보 조치 및 사고 대응".into(),
            fss_ai_rmf: "100점 위험평가 보안성(30점: 보안8/안정성8/위탁관리8/프라이버시6), 금융보안원 AI 보안 안내서".into(),
            nist_ai_rmf: "MEASURE 2.7 (보안·복원력), NIST AI 600-1 (GenAI 12 Risks)".into(),
            iso_standards: "ISO/IEC 27001 연계 + ISO/IEC 42001 Annex A.7/A.10".into(),
            oecd_principles: "견고성·보안·안전 (Robustness, Security & Safety)".into(),
            eu_ai_act: "Art. 15 (Cybersecurity, Robustness against Prompt Injection & Poisoning)".into(),
            fsb_bis_imf: "FSB: 사이버 취약점 및 운영복원력(Operational Resilience)".into(),
            fed_sr_26_2: "외부 모델·벤더 변경 관리 및 보안 통제".into(),
            unified_evidence: vec![
                "프롬프트 인젝션·탈옥·데이터 오염 레드티밍 보고서".into(),
                "에이전트 최소권한·불변로그 점검표".into(),
                "비학습·비보유 계약 조항 및 개인정보 마스킹 증적".into(),
            ],
            global_gap_note: "생성형·에이전트 AI 도입으로 공격면이 모델·RAG·도구호출·공급망 전체로 확장됨.".into(),
        },
    ]
}

/// Bidirectional search across any framework term (e.g., 'MEASURE 2', '42001', 'FSB', '금융안정').
pub fn query_crosswalk(query: &str) -> Vec<CrosswalkRow> {
    let q = query.trim().to_lowercase();
    let rows = get_crosswalk();
    if q.is_empty() {
        return rows;
    }

    rows.into_iter()
        .filter(|row| {
            let haystack = format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {}",
                row.id,
                row.fsc_principle_ko,
                row.kfair_layers.join(" "),
                row.korea_ai_basic_act,
                row.fss_ai_rmf,
                row.nist_ai_rmf,
                row.iso_standards,
                row.oecd_principles,
                row.eu_ai_act,
                row.fsb_bis_imf,
                row.fed_sr_26_2,
                row.unified_evidence.join(" "),
                row.global_gap_note
            )
            .to_lowercase();
            haystack.contains(&q)
        })
        .collect()
}
