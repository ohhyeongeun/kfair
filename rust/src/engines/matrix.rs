//! K-FAIR 5x6 Matrix (30-Cell) Gap Analyzer & AI Risk Temple Diagnostics.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::models::{
    round_dp, CellStatus, KFairLayer, LifecycleStage, MatrixCellInput, MatrixGapItem,
    MatrixGapReport, MatrixGridCell,
};

struct LayerMeta {
    name_ko: &'static str,
    name_en: &'static str,
    temple_part: &'static str,
    question: &'static str,
}

fn layer_meta(layer: KFairLayer) -> LayerMeta {
    match layer {
        KFairLayer::L1 => LayerMeta {
            name_ko: "L1 가치·법규",
            name_en: "Values & Legality",
            temple_part: "초석 (Foundation Stone)",
            question: "우리는 무엇을 지키는가?",
        },
        KFairLayer::L2 => LayerMeta {
            name_ko: "L2 경영시스템·거버넌스",
            name_en: "Management System & Governance",
            temple_part: "기단 및 관통 기둥 (Stylobate & GOVERN Pillar)",
            question: "누가 책임지고 부결할 수 있는가?",
        },
        KFairLayer::L3 => LayerMeta {
            name_ko: "L3 리스크 프로세스·측정",
            name_en: "Risk Process & Measurement",
            temple_part: "세 기둥 (MAP · MEASURE · MANAGE)",
            question: "얼마나 위험하며 어떻게 측정하는가?",
        },
        KFairLayer::L4 => LayerMeta {
            name_ko: "L4 실행 통제·보안·설명",
            name_en: "Execution Controls, XAI & Security",
            temple_part: "기둥 상부 통제 띠 (Control Band)",
            question: "어떻게 통제하고 로그로 증명하는가?",
        },
        KFairLayer::L5 => LayerMeta {
            name_ko: "L5 금융안정·제3자·공급망",
            name_en: "Financial Stability & Supply Chain",
            temple_part: "지붕 보 (Roof Beam — FSB 4 Vulnerabilities)",
            question: "시스템 전체와 공급망은 안전한가?",
        },
    }
}

fn stage_label(stage: LifecycleStage) -> &'static str {
    match stage {
        LifecycleStage::S1Planning => "① 기획·설계",
        LifecycleStage::S2Data => "② 데이터 수집·처리",
        LifecycleStage::S3Development => "③ 모델 개발",
        LifecycleStage::S4Implementation => "④ 시스템 구현",
        LifecycleStage::S5Operation => "⑤ 운영·모니터링",
        LifecycleStage::S6Retirement => "⑥ 폐기·재평가",
    }
}

struct CellCatalogMeta {
    activity: &'static str,
    owner: &'static str,
    evidence: &'static str,
    pre_launch_mandatory: bool,
}

fn catalog_meta(layer: KFairLayer, stage: LifecycleStage) -> CellCatalogMeta {
    use KFairLayer::*;
    use LifecycleStage::*;
    match (layer, stage) {
        // L1
        (L1, S1Planning) => CellCatalogMeta {
            activity: "적용 법규 매핑·고영향 AI 2단계 판정·사업자 지위 확정",
            owner: "준법감시부 / 사업부",
            evidence: "법령 매핑표, 고영향 AI 판정서, 사업자 지위 판별서",
            pre_launch_mandatory: true,
        },
        (L1, S2Data) => CellCatalogMeta {
            activity: "개인정보·신용정보 수집 적법성 및 민감정보·대리변수 점검",
            owner: "개인정보보호팀 / 데이터팀",
            evidence: "데이터 적법성 검토서, 대리변수 스크리닝 보고서",
            pre_launch_mandatory: true,
        },
        (L1, S3Development) => CellCatalogMeta {
            activity: "공정성 기준선 및 이해상충 방지 정책 반영",
            owner: "AI개발팀 / 준법감시부",
            evidence: "공정성 지표 기준서, 이해상충 검토 기록",
            pre_launch_mandatory: true,
        },
        (L1, S4Implementation) => CellCatalogMeta {
            activity: "고객 사전고지·AI 생성물 표시·동의 UI 구현",
            owner: "사업부 / 채널개발팀",
            evidence: "사전고지 화면 증적, 약관·안내문 승인본",
            pre_launch_mandatory: true,
        },
        (L1, S5Operation) => CellCatalogMeta {
            activity: "고객 설명요구권·이의제기·피해구제 채널 운영",
            owner: "소비자보호부 / 고객센터",
            evidence: "이의제기 처리대장, 거절사유 안내 이력",
            pre_launch_mandatory: true,
        },
        (L1, S6Retirement) => CellCatalogMeta {
            activity: "법정 보존의무 이행(문서·로그) 및 데이터 파기 검증",
            owner: "준법감시부 / 정보보호팀",
            evidence: "보존기간 관리대장, 파기확인서",
            pre_launch_mandatory: false,
        },
        // L2
        (L2, S1Planning) => CellCatalogMeta {
            activity: "AI 윤리위원회/위험관리위원회 심의 및 인벤토리 사전 등재",
            owner: "AI전담조직 / 위원회 사무국",
            evidence: "위원회 상정 안건·의결서(반대의견 포함), 인벤토리 ID",
            pre_launch_mandatory: true,
        },
        (L2, S2Data) => CellCatalogMeta {
            activity: "데이터 거버넌스 매뉴얼 적용 및 소유권·접근권한 지정",
            owner: "데이터거버넌스팀",
            evidence: "데이터 계보(Lineage) 문서, 접근권한 승인표",
            pre_launch_mandatory: true,
        },
        (L2, S3Development) => CellCatalogMeta {
            activity: "개발 내규 3단 체계 적용 및 형상·변경관리 대장 기록",
            owner: "AI개발팀 / MLOps팀",
            evidence: "모델 카드(Model Card), 변경관리 승인 기록",
            pre_launch_mandatory: true,
        },
        (L2, S4Implementation) => CellCatalogMeta {
            activity: "신규 서비스 운영 이관 승인(전담조직 독립 확인)",
            owner: "AI전담조직 / IT운영팀",
            evidence: "운영 이관 승인서, RACI 책임배분표",
            pre_launch_mandatory: true,
        },
        (L2, S5Operation) => CellCatalogMeta {
            activity: "정기 이사회·위원회 보고, 예외승인 관리 및 내부감사",
            owner: "CRO실 / 내부감사부",
            evidence: "분기 KRI 보고서, 예외승인(만료일 포함) 대장, 감사보고서",
            pre_launch_mandatory: false,
        },
        (L2, S6Retirement) => CellCatalogMeta {
            activity: "폐기 의결, 인벤토리 상태 전환 및 기록 보존",
            owner: "AI전담조직 / 위원회 사무국",
            evidence: "폐기 의결서, 인벤토리 은퇴 이력",
            pre_launch_mandatory: false,
        },
        // L3
        (L3, S1Planning) => CellCatalogMeta {
            activity: "위험평가 항목·배점 확정 및 ISO 42005 영향평가 착수",
            owner: "위험관리전담조직 / 사업부",
            evidence: "사전 승인된 배점표, 초기 위험평가 워크시트",
            pre_launch_mandatory: true,
        },
        (L3, S2Data) => CellCatalogMeta {
            activity: "데이터 품질·대표성·결측·라벨 편향 정량 측정",
            owner: "데이터사이언스팀 / 검증팀",
            evidence: "데이터 품질 진단서, 집단별 분포 리포트",
            pre_launch_mandatory: true,
        },
        (L3, S3Development) => CellCatalogMeta {
            activity: "성능·편향·공정성 지표 측정 및 경감조치 이행률 산정",
            owner: "모델검증팀 / AI개발팀",
            evidence: "독립 검증보고서, 1선·2선 캘리브레이션 기록",
            pre_launch_mandatory: true,
        },
        (L3, S4Implementation) => CellCatalogMeta {
            activity: "출시 전 잔여위험 확정(25/50/75 등급) 및 경감 검증",
            owner: "위험관리전담조직",
            evidence: "최종 위험등급 확정서, 이행률 증적 대사표",
            pre_launch_mandatory: true,
        },
        (L3, S5Operation) => CellCatalogMeta {
            activity: "PSI/개념 드리프트 상시 추적, 잔여위험 재평가·등급 재조정",
            owner: "모델리스크관리팀",
            evidence: "드리프트 모니터링 리포트, 정기/수시 재평가서",
            pre_launch_mandatory: false,
        },
        (L3, S6Retirement) => CellCatalogMeta {
            activity: "최종 위험 종결 문서화 및 교훈(Lessons Learned) 환류",
            owner: "위험관리전담조직",
            evidence: "최종 위험 종결 보고서",
            pre_launch_mandatory: false,
        },
        // L4
        (L4, S1Planning) => CellCatalogMeta {
            activity: "인적 개입 수준(HITL/HOTL/HIC) 및 에이전트 권한경계 설계",
            owner: "사업부 / 보안아키텍트",
            evidence: "인적 개입 설계서, 권한경계·한도 명세서",
            pre_launch_mandatory: true,
        },
        (L4, S2Data) => CellCatalogMeta {
            activity: "개인정보 마스킹·가명처리·RAG 문서 수명·격리 설계",
            owner: "정보보호팀 / 데이터엔지니어링",
            evidence: "마스킹 검증 결과, RAG 문서 승인·격리 정책",
            pre_launch_mandatory: true,
        },
        (L4, S3Development) => CellCatalogMeta {
            activity: "설명가능성(XAI/거절사유)·가드레일·적대적 방어 적용",
            owner: "AI개발팀 / AI보안팀",
            evidence: "XAI/거절사유 검증표, 가드레일 테스트 결과",
            pre_launch_mandatory: true,
        },
        (L4, S4Implementation) => CellCatalogMeta {
            activity: "긴급정지(Kill-Switch)·오버라이드·불변로그 구현 및 사전 레드티밍",
            owner: "IT개발팀 / 정보보호팀",
            evidence: "Kill-Switch 작동 시험 로그, 사전 레드티밍 결과서",
            pre_launch_mandatory: true,
        },
        (L4, S5Operation) => CellCatalogMeta {
            activity: "정기 레드티밍·이상행동 탐지·오버라이드 사유 충실도 점검",
            owner: "보안관제팀 / 현업운영팀",
            evidence: "레드티밍 보고서, 오버라이드·무검토 승인율 로그",
            pre_launch_mandatory: false,
        },
        (L4, S6Retirement) => CellCatalogMeta {
            activity: "권한 회수·API 키 폐기·통제 해제 승인 절차",
            owner: "IT운영팀 / 정보보호팀",
            evidence: "권한 회수 확인서, 통제 해제 승인 기록",
            pre_launch_mandatory: false,
        },
        // L5
        (L5, S1Planning) => CellCatalogMeta {
            activity: "제3자 의존·공통원인 집중도 사전평가 및 금융안정 6트리거 검토",
            owner: "리스크관리부 / 구매·법무팀",
            evidence: "제3자 사전실사서, 금융안정 트리거 의견서",
            pre_launch_mandatory: true,
        },
        (L5, S2Data) => CellCatalogMeta {
            activity: "외부 데이터·오라클·임베딩 소스 공통성 및 재위탁 사슬 점검",
            owner: "데이터팀 / 제3자관리팀",
            evidence: "외부 데이터 공급망 목록, 재위탁 현황표",
            pre_launch_mandatory: false,
        },
        (L5, S3Development) => CellCatalogMeta {
            activity: "모델 동조화·허딩 위험평가 및 AI/ML-BOM 초안 생성",
            owner: "아키텍처팀 / 모델검증팀",
            evidence: "AI/ML-BOM(버전 고정 포함), 동조화 검토서",
            pre_launch_mandatory: true,
        },
        (L5, S4Implementation) => CellCatalogMeta {
            activity: "백업모형·수동전환 경로 설계, 계약 감사권·출구특약 및 기준선 고정",
            owner: "IT운영팀 / 법무팀",
            evidence: "백업 전환 설계·검증기준서, 계약 특약, 운영 기준선",
            pre_launch_mandatory: true,
        },
        (L5, S5Operation) => CellCatalogMeta {
            activity: "공급망 KRI 모니터링, 도상·전환훈련 및 AI 인시던트 감독보고",
            owner: "BCP팀 / CRO실",
            evidence: "전환훈련 결과서, 사고 보고·정보공유 이력",
            pre_launch_mandatory: false,
        },
        (L5, S6Retirement) => CellCatalogMeta {
            activity: "출구전략 실행, 데이터·프롬프트 반환/삭제 및 등록부·BOM 갱신",
            owner: "구매·법무팀 / IT운영팀",
            evidence: "출구 실행 확인서, 벤더 데이터 삭제증명서",
            pre_launch_mandatory: false,
        },
    }
}

/// Generate all 30 cells of the K-FAIR 5x6 matrix.
pub fn build_default_matrix(default_status: CellStatus) -> Vec<MatrixCellInput> {
    let mut cells = Vec::with_capacity(30);
    for layer in KFairLayer::ALL {
        for stage in LifecycleStage::ALL {
            let meta = catalog_meta(layer, stage);
            cells.push(MatrixCellInput {
                layer,
                stage,
                status: default_status,
                owner: meta.owner.to_string(),
                evidence: if default_status == CellStatus::Ready {
                    meta.evidence.to_string()
                } else {
                    String::new()
                },
                is_inferred: false,
                notes: String::new(),
            });
        }
    }
    cells
}

/// Analyze 5x6 (30-cell) readiness, identify pre-launch blockers, and draft conditional approval.
pub fn analyze_matrix_gaps(usecase_id: &str, cells: &[MatrixCellInput]) -> MatrixGapReport {
    let cell_map: HashMap<(KFairLayer, LifecycleStage), &MatrixCellInput> =
        cells.iter().map(|c| ((c.layer, c.stage), c)).collect();

    let mut grid = Vec::with_capacity(30);
    let mut applicable = 0usize;
    let mut ready = 0usize;
    let mut partial = 0usize;
    let mut missing = 0usize;
    let mut blockers = Vec::new();
    let mut post_60d = Vec::new();
    let mut inferred = Vec::new();

    for layer in KFairLayer::ALL {
        let l_meta = layer_meta(layer);
        for stage in LifecycleStage::ALL {
            let meta = catalog_meta(layer, stage);
            let s_label = stage_label(stage);
            let coord = format!("{}-{}", layer.as_str(), stage.as_str());

            let (status, owner, evidence, is_inferred) = match cell_map.get(&(layer, stage)) {
                Some(c) => (
                    c.status,
                    if c.owner.is_empty() {
                        meta.owner.to_string()
                    } else {
                        c.owner.clone()
                    },
                    c.evidence.clone(),
                    c.is_inferred,
                ),
                None => (
                    CellStatus::Missing,
                    meta.owner.to_string(),
                    String::new(),
                    false,
                ),
            };

            if is_inferred {
                inferred.push(coord.clone());
            }

            if status != CellStatus::NotApplicable {
                applicable += 1;
                match status {
                    CellStatus::Ready => ready += 1,
                    CellStatus::Partial => partial += 1,
                    CellStatus::Missing => missing += 1,
                    CellStatus::NotApplicable => {}
                }

                if matches!(status, CellStatus::Missing | CellStatus::Partial) {
                    let gap_entry = MatrixGapItem {
                        coord: coord.clone(),
                        layer: layer.as_str().to_string(),
                        stage: stage.as_str().to_string(),
                        stage_label: s_label.to_string(),
                        status: status.as_str().to_string(),
                        activity: meta.activity.to_string(),
                        recommended_owner: owner.clone(),
                        expected_evidence: meta.evidence.to_string(),
                    };
                    if meta.pre_launch_mandatory {
                        blockers.push(gap_entry);
                    } else {
                        post_60d.push(gap_entry);
                    }
                }
            }

            grid.push(MatrixGridCell {
                coord,
                layer: layer.as_str().to_string(),
                layer_name: l_meta.name_ko.to_string(),
                stage: stage.as_str().to_string(),
                stage_label: s_label.to_string(),
                status: status.as_str().to_string(),
                pre_launch_mandatory: meta.pre_launch_mandatory,
                activity: meta.activity.to_string(),
                owner,
                evidence,
                expected_evidence: meta.evidence.to_string(),
                is_inferred,
            });
        }
    }

    let readiness_pct = if applicable > 0 {
        round_dp(
            (ready as f64 + 0.5 * partial as f64) / applicable as f64 * 100.0,
            1,
        )
    } else {
        100.0
    };

    let (recommendation, draft) = if blockers.is_empty() && post_60d.is_empty() {
        (
            "승인 권고 (Approve): 30개 셀 기준 공백 없음.".to_string(),
            vec![
                format!("의결 주문 1: {}의 출시를 승인한다.", usecase_id),
                "의결 주문 2: 운영 단계 정기 모니터링 및 12개월 주기 재평가를 수행한다."
                    .to_string(),
            ],
        )
    } else if blockers.len() <= 3 {
        let blocker_coords = blockers
            .iter()
            .map(|b| b.coord.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let post_coords = if post_60d.is_empty() {
            "없음".to_string()
        } else {
            post_60d
                .iter()
                .map(|p| p.coord.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        (
            format!(
                "조건부 승인 권고 (Conditional Approval): 출시 전 필수 보완 {}건({}) 완료 조건부 승인.",
                blockers.len(),
                blocker_coords
            ),
            vec![
                format!(
                    "의결 주문 1: 출시 전 필수 공백 {}개 셀({})의 증적 보완 및 전담조직 확인을 선행 조건으로 출시를 승인한다.",
                    blockers.len(),
                    blocker_coords
                ),
                format!(
                    "의결 주문 2: 후속 공백 {}개 셀({})은 출시 후 60일 이내 보완 계획을 제출하고 차기 위원회에 이행 결과를 보고한다.",
                    post_60d.len(),
                    post_coords
                ),
                "의결 주문 3: 기한 내 미이행 시 신규 가입·자동실행을 일시 중지(Kill-Switch)한다."
                    .to_string(),
            ],
        )
    } else {
        let blocker_coords = blockers
            .iter()
            .take(6)
            .map(|b| b.coord.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        (
            format!(
                "심의 보류 권고 (Defer / Hold): 출시 전 필수 공백이 {}건({} 등)으로 과다하여 보완 후 재상정 필요.",
                blockers.len(),
                blocker_coords
            ),
            vec![
                format!(
                    "의결 주문 1: {}의 출시 심의를 보류한다(출시 전 필수 공백 {}건).",
                    usecase_id,
                    blockers.len()
                ),
                format!(
                    "의결 주문 2: 사업부 및 전담조직은 필수 공백({} 등)을 해소하고 2선 검증을 완료한 뒤 차기 위원회에 재상정한다.",
                    blocker_coords
                ),
                "의결 주문 3: 추정(Inferred) 표기 셀은 기획·개발부서 합동 확인회의를 거쳐 확정한다."
                    .to_string(),
            ],
        )
    };

    MatrixGapReport {
        usecase_id: usecase_id.to_string(),
        total_cells: 30,
        applicable_cells: applicable,
        ready_cells: ready,
        partial_cells: partial,
        missing_cells: missing,
        readiness_pct,
        pre_launch_blockers: blockers,
        post_launch_60d_items: post_60d,
        inferred_cells: inferred,
        recommendation,
        committee_resolution_draft: draft,
        grid,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TempleLayerSpec {
    pub layer: String,
    pub name_ko: String,
    pub name_en: String,
    pub temple_part: String,
    pub question: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TempleStructure {
    pub capstone: String,
    pub build_order: String,
    pub audit_order: String,
    pub ground_axis: Vec<String>,
    pub layers: Vec<TempleLayerSpec>,
}

/// Return the K-FAIR 'AI Risk Temple' visual & diagnostic specification.
pub fn get_temple_structure() -> TempleStructure {
    let layers = [
        KFairLayer::L5,
        KFairLayer::L4,
        KFairLayer::L3,
        KFairLayer::L2,
        KFairLayer::L1,
    ]
    .into_iter()
    .map(|l| {
        let m = layer_meta(l);
        TempleLayerSpec {
            layer: l.as_str().to_string(),
            name_ko: m.name_ko.to_string(),
            name_en: m.name_en.to_string(),
            temple_part: m.temple_part.to_string(),
            question: m.question.to_string(),
        }
    })
    .collect();

    TempleStructure {
        capstone: "신뢰받는 AI 금융 · 금융안정 (Trusted Financial AI & Stability)".to_string(),
        build_order: "Bottom-Up (초석 L1 → 기단 L2 → 기둥 L3 → 통제 띠 L4 → 지붕 L5)".to_string(),
        audit_order: "Top-Down (지붕 L5 이상징후 → 통제 L4 → 측정 L3 → 책임 L2 → 가치·법규 L1)"
            .to_string(),
        ground_axis: LifecycleStage::ALL
            .iter()
            .map(|s| stage_label(*s).to_string())
            .collect(),
        layers,
    }
}
