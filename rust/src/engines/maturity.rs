//! K-FAIR Chapter 28 Maturity Diagnosis, 18-Month Roadmap & Board 12-KRI Briefing Pack.

use std::collections::HashMap;

use crate::models::{
    BoardKri, BoardSlide, KFairLayer, MaturityInput, MaturityLayerResult, MaturityReport,
    RoadmapPhase,
};

pub fn maturity_level_name(level: u8) -> &'static str {
    match level {
        1 => "Level 1: 임시적 (Ad-hoc)",
        2 => "Level 2: 인지 (Aware)",
        3 => "Level 3: 정착 (Established)",
        4 => "Level 4: 검증 (Verified)",
        5 => "Level 5: 최적화 (Optimizing)",
        _ => "Level 1: 임시적 (Ad-hoc)",
    }
}

pub fn board_12_kris() -> Vec<BoardKri> {
    vec![
        BoardKri {
            kri_id: "KRI-01".into(),
            layer: "L1/L2".into(),
            name: "미등록(섀도우) AI 적발 건수".into(),
            threshold: "0건 지향 (분기 1건 이상 경보)".into(),
            board_question: "인벤토리 바깥에서 운영 중인 AI를 어떻게 탐지하고 있으며, 적발 시 중단 권한이 작동하는가?".into(),
        },
        BoardKri {
            kri_id: "KRI-02".into(),
            layer: "L1/L2".into(),
            name: "고영향 AI 법정 책무 이행률".into(),
            threshold: "100% (미달 시 즉시 출시 보류)".into(),
            board_question: "고영향 판정 서비스 중 업권법 갈음 증적이 누락되거나 기한이 임박한 건은 없는가?".into(),
        },
        BoardKri {
            kri_id: "KRI-03".into(),
            layer: "L2".into(),
            name: "위원회 부결 및 조건부 승인 비율".into(),
            threshold: "0% 지속 시 형식화(고무도장) 경보".into(),
            board_question: "위원회가 실제로 '아니오'라고 말할 수 있는가? 조건부 승인의 후속 기한은 지켜졌는가?".into(),
        },
        BoardKri {
            kri_id: "KRI-04".into(),
            layer: "L3".into(),
            name: "1선 vs 2선 평가자 간 점수 편차 추세".into(),
            threshold: "평균 편차 10점 초과 또는 등급 불일치율 > 15%".into(),
            board_question: "사업부와 전담조직의 점수 격차가 문항 해석 때문인가, 이행률 인정기준 미비 때문인가?".into(),
        },
        BoardKri {
            kri_id: "KRI-05".into(),
            layer: "L3".into(),
            name: "고위험·초고위험 서비스 비중 및 증감".into(),
            threshold: "전분기 대비 급증 또는 미검증 고위험 > 0건".into(),
            board_question: "새로 고위험으로 분류된 서비스에 독립 검증과 예산·인력이 비례해 배분되었는가?".into(),
        },
        BoardKri {
            kri_id: "KRI-06".into(),
            layer: "L3".into(),
            name: "재평가 시효(12개월) 초과·드리프트 경보 미조치 건수".into(),
            threshold: "고위험 0건".into(),
            board_question: "성능이 저하된 '좀비 모델'이 재평가 없이 고객 거래에 계속 쓰이고 있지는 않은가?".into(),
        },
        BoardKri {
            kri_id: "KRI-07".into(),
            layer: "L4".into(),
            name: "HITL 무검토 승인율 (Rubber-Stamping Rate)".into(),
            threshold: "임계 시간 미만 일괄 승인 > 5% 경보".into(),
            board_question: "인간 개입이 형식적 클릭에 그치고 있지 않은가? 심사 인력의 처리 용량은 적정한가?".into(),
        },
        BoardKri {
            kri_id: "KRI-08".into(),
            layer: "L4".into(),
            name: "오버라이드 사유 충실도 및 예외 승인 만료 관리".into(),
            threshold: "사유 미기재/형식 기재 > 2% 또는 만료 초과 예외 > 0건".into(),
            board_question: "사람이 AI 판단을 뒤집었을 때 그 근거가 사후 감사 가능한 수준으로 남는가?".into(),
        },
        BoardKri {
            kri_id: "KRI-09".into(),
            layer: "L4".into(),
            name: "레드티밍·보안 취약점 중대 발견 및 미종결 CAPA".into(),
            threshold: "중대 취약점 미종결 0건".into(),
            board_question: "생성형·에이전트 AI의 프롬프트 인젝션과 권한 우회 시험에서 발견된 결함이 닫혔는가?".into(),
        },
        BoardKri {
            kri_id: "KRI-10".into(),
            layer: "L5".into(),
            name: "단일 공급자·공통 모델 계열 중요 서비스 집중도".into(),
            threshold: "이사회 위험선호도 한도 초과(예: > 40%) 경보".into(),
            board_question: "어느 한 파운데이션 모델이나 클라우드가 오전 9시에 멈추면 어떤 고객·업무가 동시에 서는가?".into(),
        },
        BoardKri {
            kri_id: "KRI-11".into(),
            layer: "L5".into(),
            name: "백업모형 3요건(보유·훈련·검증기준) 충족률".into(),
            threshold: "고위험 중요 서비스 100%".into(),
            board_question: "오늘 당장 백업으로 전환했을 때 우리가 신뢰할 수 있는 최소 서비스 수준은 검증되었는가?".into(),
        },
        BoardKri {
            kri_id: "KRI-12".into(),
            layer: "L5".into(),
            name: "AI 인시던트·근접사고 보고 건수 및 봉쇄·보고 소요시간".into(),
            threshold: "중대 사고 보고 지연 0건 (근접사고 0건 지속 시 미신고 문화 점검)".into(),
            board_question: "지난 분기에 나쁜 소식(빨간불)이 지체 없이 이 테이블까지 올라왔는가?".into(),
        },
    ]
}

/// Evaluate L1-L5 maturity using the Evidence-Gated & Weakest-Link (min) rules.
pub fn evaluate_maturity(inp: &MaturityInput) -> MaturityReport {
    let layer_map: HashMap<KFairLayer, _> = inp.layers.iter().map(|it| (it.layer, it)).collect();

    let mut layer_results = Vec::with_capacity(5);
    let mut evidence_warnings = Vec::new();
    let mut verified_levels = Vec::with_capacity(5);

    for layer in KFairLayer::ALL {
        let entry = layer_map.get(&layer).copied();
        let claimed = entry.map(|e| e.claimed_level.clamp(1, 5)).unwrap_or(1);
        let evidences: Vec<String> = entry
            .map(|e| {
                e.evidences
                    .iter()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        let verified = if claimed >= 4 && evidences.len() < 3 {
            let v = claimed.min(if !evidences.is_empty() { 2 } else { 1 });
            evidence_warnings.push(format!(
                "[{}] Level {} 주장 대비 작동 증거(로그·실적)가 {}건으로 부족하여 Level {}로 하향 판정(증거 부채).",
                layer.as_str(),
                claimed,
                evidences.len(),
                v
            ));
            v
        } else if claimed == 3 && evidences.len() < 2 {
            let v = if !evidences.is_empty() { 2 } else { 1 };
            evidence_warnings.push(format!(
                "[{}] Level 3 주장 대비 위원회·평가 실적 증적이 부족({}건)하여 Level {}로 하향 판정(증거 부채).",
                layer.as_str(),
                evidences.len(),
                v
            ));
            v
        } else if claimed == 2 && evidences.is_empty() {
            evidence_warnings.push(format!(
                "[{}] Level 2 주장 대비 최소 문서 증적 부재로 Level 1로 하향 판정.",
                layer.as_str()
            ));
            1
        } else {
            claimed
        };

        verified_levels.push((layer, verified));
        layer_results.push(MaturityLayerResult {
            layer: layer.as_str().to_string(),
            claimed_level: claimed,
            verified_level: verified,
            level_name: maturity_level_name(verified).to_string(),
            evidence_count: evidences.len(),
            evidences,
            downgraded: verified < claimed,
        });
    }

    let effective_level = verified_levels
        .iter()
        .map(|(_, lvl)| *lvl)
        .min()
        .unwrap_or(1);
    let weakest_layers: Vec<String> = verified_levels
        .iter()
        .filter(|(_, lvl)| *lvl == effective_level)
        .map(|(layer, _)| layer.as_str().to_string())
        .collect();

    let mut roadmap = vec![
        RoadmapPhase {
            phase: "Phase 1 · 1분기 (0~3개월)".into(),
            theme: "보이게 하라 (Make Visible)".into(),
            temple_layers: vec!["L1".into(), "L2".into(), "L5(장부)".into()],
            milestones: vec![
                "전사 AI 유스케이스 인벤토리 전수 조사 및 섀도우 AI 식별".into(),
                "K-FAIR 5×6 공백 셀 지도 작성 및 제3자 서비스 등록부 착수".into(),
                "AI 윤리위원회·독립 전담조직의 정지·보류 권한을 내규에 명문화".into(),
            ],
            board_checkpoint: "전사 AI 인벤토리 100% 등록 및 전담조직 정지·보류 권한 의결 확인".into(),
        },
        RoadmapPhase {
            phase: "Phase 2 · 2~3분기 (4~9개월)".into(),
            theme: "측정할 수 있게 하라 (Make Measurable)".into(),
            temple_layers: vec!["L3".into(), "L4(필수)".into()],
            milestones: vec![
                "4개 정량 원칙(100점) 채점기준서 및 경감 이행률 인정기준서 위원회 승인".into(),
                "전 서비스 위험평가 1회전 완료 및 고영향·고위험 서비스 필수 통제(HITL·오버라이드·Kill-Switch) 이행".into(),
                "1선 사업부 vs 2선 전담조직 첫 캘리브레이션 세션 실시".into(),
            ],
            board_checkpoint: "고위험·고영향 서비스 목록 확정 및 첫 캘리브레이션 편차 보고서 접수".into(),
        },
        RoadmapPhase {
            phase: "Phase 3 · 4~5분기 (10~15개월)".into(),
            theme: "검증하게 하라 (Make Verifiable)".into(),
            temple_layers: vec!["L4(로그)".into(), "L5(복원력)".into()],
            milestones: vec![
                "AI/ML-BOM 구축 및 운영 기준선 3장부 대사 자동화".into(),
                "백업모형 전환훈련·검증기준 수립 및 자체 운영복원력 도상훈련 1회 실시".into(),
                "통제 로그 지표화(무검토 승인율·오버라이드 충실도·레드티밍) 및 이사회 12-KRI 대시보드 가동".into(),
            ],
            board_checkpoint: "도상훈련 발견사항 시정결과 및 이사회 KRI 분기 정례 보고 개시".into(),
        },
        RoadmapPhase {
            phase: "Phase 4 · 6분기 (16~18개월)".into(),
            theme: "순환하게 하라 (Make Cyclical)".into(),
            temple_layers: vec!["L1~L5 전 계층".into()],
            milestones: vec![
                "K-FAIR 성숙도 재진단 및 최저 계층 끌어올리기 검증".into(),
                "도상훈련·내부감사 발견사항의 내규·설계 개정 환류 및 재평가 트리거 자동화".into(),
                "필요 시 ISO/IEC 42001(AIMS) 인증 착수 및 K-FAIR 크로스워크 증적 연계".into(),
            ],
            board_checkpoint: "실효 성숙도 등급 상향 확인 및 차기 연도 위험선호도·한도 갱신".into(),
        },
    ];

    if inp.include_agentic_extension {
        if let Some(last) = roadmap.last_mut() {
            last.milestones.push(
                "[에이전트 확장] 자율 AI 에이전트 권한경계·위임 한도·불변 실행 로그·비가역 HITL 관문 재설계 및 시범 검증".into(),
            );
        }
    }

    let weakest_str = weakest_layers.join(", ");
    let layer_summary = layer_results
        .iter()
        .map(|r| format!("{}=Lv.{}", r.layer, r.verified_level))
        .collect::<Vec<_>>()
        .join(", ");

    let board_3slide = vec![
        BoardSlide {
            slide: 1,
            title: "위치 (Position) — K-FAIR 계층별 성숙도 진단".into(),
            key_message: format!(
                "{}의 실효 성숙도는 {} (최저 계층: {})",
                inp.organization_name,
                maturity_level_name(effective_level),
                weakest_str
            ),
            bullets: vec![
                format!("계층별 검증 등급: {}", layer_summary),
                format!(
                    "증거 부채(하향 조정) 건수: {}건 — 선언이 아닌 작동 로그 기준 판정",
                    evidence_warnings.len()
                ),
                format!(
                    "최우선 보강 대상: 신전 구조상 가장 취약한 {} 계층 우선 보강",
                    weakest_str
                ),
            ],
        },
        BoardSlide {
            slide: 2,
            title: "경로 (Path) — 18개월 4단계 구축 로드맵".into(),
            key_message:
                "신전 구축 순서(보이게 → 측정하게 → 검증하게 → 순환하게)에 따른 분기별 이사회 확인 지점"
                    .into(),
            bullets: roadmap
                .iter()
                .map(|p| format!("{} ({}): {}", p.phase, p.theme, p.board_checkpoint))
                .collect(),
        },
        BoardSlide {
            slide: 3,
            title: "요청 (Decision) — 이사회 의결 요청사항".into(),
            key_message:
                "이사회가 승인하는 것은 단순 예산이 아니라 '나쁜 소식이 지연 없이 도달하는 경로'입니다."
                    .into(),
            bullets: vec![
                "의결 1 (권한): 독립 AI 전담조직 및 위원회의 서비스 출시 보류·중단(Kill-Switch) 권한 부여".into(),
                "의결 2 (자원): 18개월 로드맵 이행 예산 및 융합 전문인력(통계·보안·법규) 내부 양성 트랙 승인".into(),
                "의결 3 (보고 경로): 계층당 2~3개 총 12개 KRI 대시보드의 분기 정례 이사회 보고 신설".into(),
            ],
        },
    ];

    MaturityReport {
        organization_name: inp.organization_name.clone(),
        layer_results,
        effective_level,
        effective_level_name: maturity_level_name(effective_level).to_string(),
        weakest_layers,
        evidence_debt_warnings: evidence_warnings,
        roadmap_18m: roadmap,
        board_kris: board_12_kris(),
        board_3slide_pack: board_3slide,
    }
}
