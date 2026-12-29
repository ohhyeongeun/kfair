//! All 12 Financial Sector Risk Profiles & Control Playbooks under K-FAIR.

use serde::{Deserialize, Serialize};

use crate::models::FinancialSector;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectorProfile {
    pub sector: String,
    pub name_ko: String,
    pub focus_areas: Vec<String>,
    pub key_laws: Vec<String>,
    pub top_risks: Vec<String>,
    pub priority_layers: Vec<String>,
    pub key_controls: Vec<String>,
}

/// Return the K-FAIR profile for a specific financial sector.
pub fn get_sector_profile(sector: FinancialSector) -> SectorProfile {
    match sector {
        FinancialSector::Banking => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "은행 (Banking)".into(),
            focus_areas: vec![
                "신용평가(CSS)".into(),
                "여신심사".into(),
                "대출서류 진위 판별".into(),
                "AML 이상거래 탐지".into(),
            ],
            key_laws: vec![
                "은행법".into(),
                "신용정보법(제36조의2 자동화평가 대응권)".into(),
                "금융소비자보호법".into(),
                "인공지능기본법(고영향 AI)".into(),
            ],
            top_risks: vec![
                "대리변수(거주지·소비패턴 등)로 인한 간접 차별 및 공정성-성능 트레이드오프".into(),
                "신용평가 거절사유와 실제 모델 기여요인(SHAP 등) 간 괴리".into(),
                "생성형 AI 기반 위변조 서류(급여명세서·재직증명서) 침투".into(),
                "거시경제 급변 시 데이터·개념 드리프트 및 벤더 모형 무통보 변경".into(),
            ],
            priority_layers: vec!["L1".into(), "L3".into(), "L4".into()],
            key_controls: vec![
                "고영향 AI 2단계 판정 + 신용정보법 대응권·설명 절차 연계 문서화".into(),
                "대리변수 스크리닝(상관분석·집단별 승인율 격차) 및 모델 독립검증(Effective Challenge)".into(),
                "거절사유 코드와 실제 모델 피처 기여도 표본 대조".into(),
                "PSI/개념 드리프트 임계치 연동 자동 재평가 트리거".into(),
            ],
        },
        FinancialSector::CardCredit => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "여신전문·카드 (Credit Card & Specialty Finance)".into(),
            focus_areas: vec![
                "실시간 FDS(부정사용 탐지)".into(),
                "한도 상향 추천".into(),
                "채권추심·모집 알고리즘".into(),
            ],
            key_laws: vec![
                "여신전문금융업법".into(),
                "신용정보법".into(),
                "개인정보보호법".into(),
                "전자금융거래법".into(),
            ],
            top_risks: vec![
                "실시간 승인·차단의 오탐(정상고객 불편) vs 미탐(부정사용 손실) 및 인력용량 삼각관계".into(),
                "재학습 지연·피드백 루프 편향으로 인한 FDS 드리프트".into(),
                "대량 개인신용정보 처리 환경에서의 목적 외 이용 및 2차 유출".into(),
                "사업부 vs 전담조직 간 위험평가 이행률 인정 기준 격차".into(),
            ],
            priority_layers: vec!["L3".into(), "L4".into(), "L5".into()],
            key_controls: vec![
                "가역적 조치(일시 차단)는 HOTL, 비가역·고액 조치는 HITL 계층화 설계".into(),
                "오탐률·미탐률·탐지인력 처리용량 연동 임계치 정기 캘리브레이션".into(),
                "개인신용정보 최소수집·가명처리·접근통제 및 2단 위험평가 인정기준서 수립".into(),
            ],
        },
        FinancialSector::Securities => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "증권 (Securities & Capital Markets)".into(),
            focus_areas: vec![
                "알고리즘 트레이딩".into(),
                "AI 투자정보·챗봇".into(),
                "불완전판매 방지".into(),
                "MTS·HTS 안정성".into(),
            ],
            key_laws: vec![
                "자본시장법(신의성실·불공정거래·시장질서교란)".into(),
                "금융소비자보호법".into(),
                "전자금융거래법".into(),
            ],
            top_risks: vec![
                "알고리즘 폭주·배포 오류 시 긴급정지(Kill-Switch) 부재 및 시장 동조화(Herding)".into(),
                "AI 챗봇 환각으로 인한 허위 투자정보 제공 및 불완전판매".into(),
                "AI 생성 허위공시·딥페이크 뉴스에 의한 시장 오염 및 시세조종 연계".into(),
                "장중 급변 시 MTS/HTS·추론 서버 장애 및 복원력(BCP) 실패".into(),
            ],
            priority_layers: vec!["L4".into(), "L5".into()],
            key_controls: vec![
                "주문 속도·규모 한도, 서킷브레이커, 즉시 롤백 및 물리적 Kill-Switch 구현".into(),
                "투자정보 생성형 AI의 공식 출처 강제(RAG 격리)·금칙어 차단·면책 고지".into(),
                "장중 장애 대비 최소 서비스 모드(BCP) 및 수동 주문 전환 훈련".into(),
            ],
        },
        FinancialSector::AssetManagement => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "자산운용 (Asset Management)".into(),
            focus_areas: vec![
                "로보어드바이저".into(),
                "AI 리서치·포트폴리오 최적화".into(),
                "펀드운용·리스크관리".into(),
            ],
            key_laws: vec![
                "자본시장법(수탁자 의무·적합성·전자적 투자조언장치)".into(),
                "금융소비자보호법".into(),
            ],
            top_risks: vec![
                "AI 워싱(실제 단순 규칙을 고도 AI로 과장 표시) 및 성과 과적합(Overfitting)".into(),
                "운용사 이해상충(자사 계열 상품 편향 추천) 및 암묵적 수수료 유도".into(),
                "동일 기반 모델·동일 알파 신호 공유로 인한 펀드 간 동조화(Herding) 시스템 리스크".into(),
                "블랙박스 포트폴리오 리밸런싱에 대한 수탁자 설명책임 결여".into(),
            ],
            priority_layers: vec!["L1".into(), "L3".into(), "L5".into()],
            key_controls: vec![
                "로보어드바이저 테스트베드·적합성 검증 및 AI 활용 범위 사실 표시(AI 워싱 방지)".into(),
                "표본 외(Out-of-Sample) 워크포워드 검증 및 이해상충 독립 점검".into(),
                "공통 신호·동일 모델 집중도 모니터링 및 투자위원회 설명가능성 보고서".into(),
            ],
        },
        FinancialSector::Insurance => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "보험 (Insurance)".into(),
            focus_areas: vec![
                "언더라이팅(인수심사)".into(),
                "보험금 청구 심사·안내 챗봇".into(),
                "보험사기 탐지(SIU)".into(),
            ],
            key_laws: vec![
                "보험업법".into(),
                "보험사기방지특별법".into(),
                "개인정보보호법(건강·민감정보)".into(),
                "인공지능기본법".into(),
            ],
            top_risks: vec![
                "청구 자동 거절에서의 HITL 형해화(무검토 클릭 승인) 및 정당 청구 배제".into(),
                "건강·텔레매틱스·유전/생활습관 대리변수에 의한 부당 차별 언더라이팅".into(),
                "보험사기 탐지(FDS) 라벨 편향(조사된 건만 라벨링되는 3중 피드백 편향)".into(),
                "외부 인슈어테크 SaaS 의존 및 민감 건강정보 국외·하위수탁자 유출".into(),
            ],
            priority_layers: vec!["L1".into(), "L3".into(), "L4".into()],
            key_controls: vec![
                "보험금 지급 거절·감액 건의 실질적 인간 검토(검토시간·반려율·오버라이드 로그 감사)".into(),
                "건강정보 최소수집·목적제한 및 대리변수 차별성 정기 검증".into(),
                "인슈어테크 SaaS의 AI/ML-BOM 등록, 재위탁 사슬 확인 및 비학습 특약".into(),
            ],
        },
        FinancialSector::VirtualAsset => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "가상자산·블록체인 (Virtual Assets & Blockchain)".into(),
            focus_areas: vec![
                "이상거래·시세조종 감시".into(),
                "온체인 AI 에이전트".into(),
                "스캠·딥페이크·드레이너 탐지".into(),
            ],
            key_laws: vec![
                "가상자산이용자보호법(1·2단계)".into(),
                "특정금융정보법(트래블룰·AML)".into(),
                "금융분야 AI 가이드라인".into(),
            ],
            top_risks: vec![
                "크로스마켓·온체인 데이터 경계 공백 및 자동화 봇 군집(Swarm) 시세조종".into(),
                "온체인 AI 에이전트의 비가역적 트랜잭션 실행(오작동 시 복구 불가)".into(),
                "딥페이크·악성 스마트컨트랙트 드레이너 및 온체인 재식별 프라이버시 침해".into(),
                "오라클·외부 피드 단일 실패점 및 거버넌스 미성숙".into(),
            ],
            priority_layers: vec!["L4".into(), "L5".into()],
            key_controls: vec![
                "온체인 에이전트에 멀티시그(Multi-sig)·거래 한도·타임락(Timelock) 강제 적용".into(),
                "오프체인-온체인 통합 이상거래 감시 및 봇 군집 탐지 모델 독립 검증".into(),
                "가상자산법 비중 상향 배점 적용(사전 위원회 승인) 및 불변 실행 로그 보존".into(),
            ],
        },
        FinancialSector::DigitalBankFintech => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "디지털뱅크·핀테크 (Digital Bank, BaaS & Embedded Finance)".into(),
            focus_areas: vec![
                "대안신용평가(씬파일러)".into(),
                "BaaS·임베디드 금융".into(),
                "슈퍼앱 알고리즘 상품배열".into(),
            ],
            key_laws: vec![
                "인터넷전문은행법".into(),
                "전자금융거래법".into(),
                "마이데이터(신용정보법)".into(),
                "금융소비자보호법".into(),
            ],
            top_risks: vec![
                "BaaS·오픈 API 파트너 다층 사슬에서의 책임 공백 및 통제 사각지대".into(),
                "비금융·행태 대안데이터 편향 및 씬파일러 포용의 이면(과잉채무·차별)".into(),
                "슈퍼앱·빅테크 종속(Lock-in) 및 알고리즘 상품배열 공정성·이해상충".into(),
                "빠른 릴리즈 주기 속 변경관리·재평가 트리거 누락".into(),
            ],
            priority_layers: vec!["L2".into(), "L3".into(), "L5".into()],
            key_controls: vec![
                "BaaS 제3자 책임배분 매트릭스(RACI) 및 파트너 AI/ML-BOM 연계".into(),
                "대안신용평가 대리변수 검증 및 자동화평가 설명요구권 API 구현".into(),
                "상품배열 알고리즘 공정성·이해상충 정기 감사 및 빅테크 출구전략 수립".into(),
            ],
        },
        FinancialSector::CapitalLease => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "캐피탈·리스 (Capital, Auto & Equipment Leasing)".into(),
            focus_areas: vec![
                "잔존가치(RV) 예측".into(),
                "오토·할부 자동심사".into(),
                "Physical AI·IoT 설비/차량 담보 모니터링".into(),
            ],
            key_laws: vec![
                "여신전문금융업법(리스·할부·신기술)".into(),
                "신용정보법".into(),
                "금융소비자보호법".into(),
            ],
            top_risks: vec![
                "전기차 가격 급락 등 구조적 레짐 변화 시 과거 데이터 기반 잔가(RV) 예측 붕괴".into(),
                "딜러 채널 편향·간접 여신 과다여신 유도 및 심사 책임 희석".into(),
                "Physical AI(차량·설비 IoT 센서) 오작동·결측·조작이 담보가치·충당금 왜곡으로 전이".into(),
                "기계·설비 담보 회수 예측 과신 및 경기 하강기 동시 부실화".into(),
            ],
            priority_layers: vec!["L3".into(), "L4".into()],
            key_controls: vec![
                "RV 예측 모형의 스트레스 테스트(전기차·금리 급변 시나리오) 및 전문가 보정(Overlay) 이력 관리".into(),
                "딜러 채널별 연체율·오버라이드율 분리 모니터링 및 편향 점검".into(),
                "Physical AI 센서 교정·이상치 탐지·현장 수동실사 대조 통제".into(),
            ],
        },
        FinancialSector::RealEstatePf => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "부동산 신탁·리츠·PF (Real Estate Trust, REITs & Project Finance)".into(),
            focus_areas: vec![
                "자동가치평가(AVM)".into(),
                "PF 공정률·조기경보".into(),
                "드론·위성·IoT 오라클".into(),
                "RWA 토큰화 기초자산 평가".into(),
            ],
            key_laws: vec![
                "부동산투자회사법".into(),
                "자본시장법".into(),
                "신탁법".into(),
                "감정평가법".into(),
            ],
            top_risks: vec![
                "거래 희소 자산에 대한 AVM 모델 과신 및 감정평가 편향".into(),
                "PF 외부 부채·우발채무 미반영으로 인한 조기경보 실패".into(),
                "드론·위성·IoT 공정률 오라클의 센서 오류·조작이 기성금 지급/사업성 판정 오류로 직결".into(),
                "RWA(실물연계자산) 오프체인 가치와 온체인 가격 간 괴리 및 리츠 자산배분 동조화".into(),
            ],
            priority_layers: vec!["L3".into(), "L4".into(), "L5".into()],
            key_controls: vec![
                "AVM 적용 가능 거래밀도 하한선 설정 및 저유동성 자산 감정평가사(HITL) 의무 검증".into(),
                "드론·위성 오라클의 다중 소스 교차검증 및 현장실사 대조 감사".into(),
                "PF 우발채무·외부지표 통합 스트레스 테스트 및 RWA 가격피드 이중화".into(),
            ],
        },
        FinancialSector::Fmi => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "금융시장인프라 (FMI: 신용평가·벤치마크·청산결제·STO)".into(),
            focus_areas: vec![
                "신용평가·지수 산출".into(),
                "벤치마크 무결성".into(),
                "청산·결제 마진콜 자동화".into(),
                "토큰증권(STO) 인프라".into(),
            ],
            key_laws: vec![
                "PFMI(금융시장인프라 원칙)".into(),
                "금융거래지표법".into(),
                "자본시장법".into(),
                "전자증권법".into(),
            ],
            top_risks: vec![
                "벤치마크·지수 산출 AI의 기초자료 밀도 저하, 자기실현적 예언 및 방법론 불투명성".into(),
                "청산·결제 자동화(마진콜)의 경기순응성(Procyclicality) 증폭 및 연쇄 유동성 경색".into(),
                "토큰증권 인프라의 권리·오라클·원장·결제 4대 경계 불일치".into(),
                "시장 핵심 인프라의 단일 AI/클라우드 공급자 집중 및 대체 불가(Systemic SPOF)".into(),
            ],
            priority_layers: vec!["L2".into(), "L4".into(), "L5".into()],
            key_controls: vec![
                "FMI 핵심 기능의 AI 의존도·집중도·대체가능성 상시 진단 및 수동 복구(Minimum Viable Ops) 보장".into(),
                "청산·마진 모형의 경기순응성 완충장치 및 개입 임계치(HITL/Kill-Switch) 명문화".into(),
                "벤치마크·지수 산출 '방법론 vs 도구' 경계 문서화 및 독립 거버넌스 검증".into(),
            ],
        },
        FinancialSector::SuptechRegulator => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "금융 규제기관 (SupTech & Supervisory AI)".into(),
            focus_areas: vec![
                "섭테크(SupTech) 이상탐지".into(),
                "자동적 행정처분 지원".into(),
                "민원·검사문서 요약".into(),
                "감독 AI 자기적용".into(),
            ],
            key_laws: vec![
                "행정기본법(자동적 처분 규율)".into(),
                "행정절차법".into(),
                "인공지능기본법(공공 고영향)".into(),
                "금융감독 관계법령".into(),
            ],
            top_risks: vec![
                "감독 AI의 탐지 편향이 검사 표본 편향으로 이어지는 자기강화 순환(Self-Reinforcing Loop)".into(),
                "행정적 제재·처분 보조 AI의 설명 부재 및 피규제자 이의제기권 침해".into(),
                "'감독자에게 면제된 권리' 착시 — 민간에 요구하는 K-FAIR를 감독 AI 자체에 미적용".into(),
                "감독 문서·제보 민감정보의 외부 모델 유출 및 환각 기반 검사 지적 오류".into(),
            ],
            priority_layers: vec!["L1".into(), "L2".into(), "L3".into(), "L4".into()],
            key_controls: vec![
                "감독 AI 자기적용 원칙(K-FAIR 동일 적용: 인벤토리·위험평가·독립검증·감사)".into(),
                "자동적 처분 영역의 실질적 담당자 판단(HITL) 및 이유 제시(설명가능성) 의무화".into(),
                "탐지형 섭테크의 무작위 대조 표본 병행(자기강화 편향 차단)".into(),
            ],
        },
        FinancialSector::GenaiAgentCross => SectorProfile {
            sector: sector.as_str().into(),
            name_ko: "생성형 AI · AI 에이전트 (전 업권 공통)".into(),
            focus_areas: vec![
                "RAG 기반 업무·상담 챗봇".into(),
                "자율 계획·도구호출 AI 에이전트".into(),
                "멀티에이전트 워크플로".into(),
            ],
            key_laws: vec![
                "인공지능기본법(생성형 표시·고영향)".into(),
                "금융분야 AI 가이드라인".into(),
                "금융보안원 AI 보안 안내서".into(),
                "개인정보보호법".into(),
            ],
            top_risks: vec![
                "RAG 문서 수명관리 실패(폐지·상충 상품약관 인용) 및 간접 프롬프트 인젝션".into(),
                "에이전트 권한 경계 이탈(조회→판단→외부발신→송금 권한 연쇄 및 범위 확장)".into(),
                "벤더 파운데이션 모델의 무통보 업데이트(:latest 별칭)로 인한 안전필터·성능 급변".into(),
                "오탐 폭증, 커버리지 공백, 딥페이크 공격 및 불변 실행 로그(Audit Trail) 누락".into(),
            ],
            priority_layers: vec!["L3".into(), "L4".into(), "L5".into()],
            key_controls: vec![
                "RAG 문서 등록·개정·격리·폐기 수명관리 및 공식 기준문서 대조 샘플링 검증".into(),
                "에이전트 신원·위임·허용도구·금액/횟수 한도 명세, 비가역 행위 HITL 강제 관문 & 즉시 권한회수".into(),
                "모든 도구 호출·인자·결과·승인 내역의 불변로그(Immutable Log) 기록 및 버전 고정(Pinning)".into(),
                "정기 적대적 레드티밍(인젝션·탈옥·권한우회) 및 백업모형·안전모드 전환훈련".into(),
            ],
        },
    }
}

/// Return summary & detailed profiles for all 12 financial sectors.
pub fn get_all_sectors() -> Vec<SectorProfile> {
    FinancialSector::ALL
        .into_iter()
        .map(get_sector_profile)
        .collect()
}
