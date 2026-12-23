"""Core Pydantic v2 domain models for the K-FAIR Financial AI Risk Framework."""

from __future__ import annotations

from datetime import date
from enum import Enum
from typing import Any

from pydantic import BaseModel, Field


class KFairLayer(str, Enum):
    """Five structural layers of the K-FAIR framework."""

    L1 = "L1"  # 가치·합법성 (Values & Legality)
    L2 = "L2"  # 경영시스템·거버넌스 (Management System & Governance)
    L3 = "L3"  # 리스크 프로세스·측정 (Risk Process & Measurement)
    L4 = "L4"  # 실행 통제·보안·설명 (Execution Controls, XAI & Security)
    L5 = "L5"  # 금융안정·제3자·공급망 (Financial Stability & Third-Party)


class LifecycleStage(str, Enum):
    """Six AI lifecycle stages forming the horizontal axis of the 5x6 matrix."""

    S1_PLANNING = "S1"  # ① 기획·설계
    S2_DATA = "S2"  # ② 데이터 수집·처리
    S3_DEVELOPMENT = "S3"  # ③ 모델 개발
    S4_IMPLEMENTATION = "S4"  # ④ 시스템 구현
    S5_OPERATION = "S5"  # ⑤ 운영·모니터링
    S6_RETIREMENT = "S6"  # ⑥ 폐기·재평가


class RiskTier(str, Enum):
    """Four risk tiers governed by the 25/50/75 thresholds and override rules."""

    LOW = "LOW"  # < 25: 완화 통제 (기본 통제 유지)
    MEDIUM = "MEDIUM"  # 25 <= x < 50: 기본 통제
    HIGH = "HIGH"  # 50 <= x < 75 (or High-Impact AI): 추가 통제 + HITL + 외부/독립검증
    CRITICAL = "CRITICAL"  # >= 75 (or Financial Stability trigger): 출시 재검토


class AIType(str, Enum):
    """AI modality / operational paradigm for tailored control testing."""

    PREDICTIVE = "predictive"  # 판단형 AI (신용평가, FDS, 언더라이팅 등)
    GENERATIVE = "generative"  # 생성형 AI (LLM, RAG 챗봇, 문서요약 등)
    AGENTIC = "agentic"  # 에이전트형 AI (자율 계획, 도구 호출, 실행)
    PHYSICAL = "physical"  # 실세계 연계 AI (IoT/센서/드론/자율설비/PF·리스)
    THIRD_PARTY = "third_party"  # 외부 SaaS / API / 위탁 AI


class FinancialSector(str, Enum):
    """Twelve financial sectors covered by K-FAIR."""

    BANKING = "banking"  # 은행
    CARD_CREDIT = "card_credit"  # 여신전문·카드
    SECURITIES = "securities"  # 증권
    ASSET_MANAGEMENT = "asset_management"  # 자산운용
    INSURANCE = "insurance"  # 보험
    VIRTUAL_ASSET = "virtual_asset"  # 가상자산·블록체인
    DIGITAL_BANK_FINTECH = "digital_bank_fintech"  # 디지털뱅크·핀테크
    CAPITAL_LEASE = "capital_lease"  # 캐피탈·리스
    REAL_ESTATE_PF = "real_estate_pf"  # 부동산 신탁·리츠·PF
    FMI = "fmi"  # 금융시장인프라 (FMI)
    SUPTECH_REGULATOR = "suptech_regulator"  # 금융 규제기관 (SupTech)
    GENAI_AGENT_CROSS = "genai_agent_cross"  # 생성형 AI·에이전트 (전 업권 공통)


class ProviderRole(str, Enum):
    """Operator classification under Korea AI Basic Act."""

    DEVELOPER = "developer"  # 인공지능개발사업자
    DEPLOYER = "deployer"  # 인공지능이용사업자
    BOTH = "both"  # 개발 및 이용 겸업
    INTERNAL_ONLY = "internal_only"  # 사내 전용 (대고객 미제공)


class RecognitionLevel(str, Enum):
    """Pre-defined evidence-based mitigation recognition levels (인정 기준서)."""

    NONE = "NONE"  # 0%: 미수립 / 미착수
    DOCUMENTED = "DOCUMENTED"  # 20%: 절차·문서 수립 완료 (미시행)
    PILOTED = "PILOTED"  # 50%: 시범 적용 / 부분 구현
    OPERATED = "OPERATED"  # 80%: 운영 정착 및 실측 로그 확보
    VERIFIED = "VERIFIED"  # 100%: 독립 검증·감사 완료 및 지속 작동 확인


RECOGNITION_RATES: dict[RecognitionLevel, float] = {
    RecognitionLevel.NONE: 0.0,
    RecognitionLevel.DOCUMENTED: 0.2,
    RecognitionLevel.PILOTED: 0.5,
    RecognitionLevel.OPERATED: 0.8,
    RecognitionLevel.VERIFIED: 1.0,
}


class PrincipleKey(str, Enum):
    """Four quantitative scoring principles (summing to 100 points by default)."""

    LEGALITY = "legality"  # 합법성 (20)
    RELIABILITY = "reliability"  # 신뢰성 (30)
    GOOD_FAITH = "good_faith"  # 신의성실 (20)
    SECURITY = "security"  # 보안성 (30)


class RiskItemAssessment(BaseModel):
    """Evaluation of one of the 16 K-FAIR quantitative risk items."""

    item_id: str
    principle: PrincipleKey
    name_ko: str
    name_en: str
    max_weight: float = Field(ge=0.0, le=100.0)
    exposure_ratio: float = Field(
        default=1.0,
        ge=0.0,
        le=1.0,
        description="Inherent risk exposure ratio (0.0=none, 1.0=full exposure).",
    )
    mitigation_rate: float = Field(
        default=0.0,
        ge=0.0,
        le=1.0,
        description="Verified mitigation implementation rate (0.0 to 1.0).",
    )
    recognition_level: RecognitionLevel | None = None
    mitigation_plan: str = ""
    evidence_ref: str = ""
    judgment_note: str = ""

    @property
    def inherent_score(self) -> float:
        return round(self.max_weight * self.exposure_ratio, 2)

    @property
    def effective_mitigation(self) -> float:
        if self.recognition_level is not None and self.mitigation_rate == 0.0:
            return RECOGNITION_RATES[self.recognition_level]
        return self.mitigation_rate

    @property
    def residual_score(self) -> float:
        return round(self.inherent_score * (1.0 - self.effective_mitigation), 2)


class HighImpactInput(BaseModel):
    """Inputs for Korea AI Basic Act Role & 2-Stage High-Impact AI determination."""

    customer_facing: bool = True
    developed_in_house_or_commissioned: bool = False
    large_scale_training_or_arch_change: bool = False
    major_functional_modification: bool = False
    in_statutory_domain: bool = Field(
        default=False,
        description="Stage 1: Used in statutory domain (e.g., loan screening, credit evaluation impacting rights/obligations).",
    )
    ai_dependency_high: bool = Field(
        default=False,
        description="Stage 2-1: High dependency on AI output in final decision (automated or rubber-stamp approval).",
    )
    uses_sensitive_or_proxy_data: bool = Field(
        default=False,
        description="Stage 2-2: Uses sensitive/discriminatory features or unscreened correlated proxy variables.",
    )
    broad_impact_or_high_frequency: bool = Field(
        default=False,
        description="Stage 2-3: High complexity, large affected user base, or high decision frequency.",
    )
    covered_by_credit_info_act: bool = False
    covered_by_fcp_act: bool = False


class HighImpactResult(BaseModel):
    """Output of Korea AI Basic Act operator & High-Impact AI evaluation."""

    provider_role: ProviderRole
    is_high_impact: bool
    stage1_domain_match: bool
    stage2_substantive_factors: list[str]
    statutory_obligations: list[dict[str, str]]
    sector_law_substitutions: list[str]
    compliance_warning: str


class StabilityTriggersInput(BaseModel):
    """Six L5 qualitative financial stability triggers (score-independent veto)."""

    critical_function_linked: bool = Field(
        default=False, description="Direct link to payment, trading, credit, customer assets, or core regulatory reporting."
    )
    shared_foundation_or_cloud: bool = Field(
        default=False, description="Multiple critical services share the same foundation model, cloud, embedding, or oracle."
    )
    market_herding_or_correlation: bool = Field(
        default=False, description="Market-facing decisions can converge on common signals/strategies."
    )
    irreversible_high_speed: bool = Field(
        default=False, description="Orders, blocks, or settlements execute faster than human review and are irreversible."
    )
    low_substitutability: bool = Field(
        default=False, description="Vendor replacement, manual fallback, or data migration is practically infeasible."
    )
    cascading_attack_or_error: bool = Field(
        default=False, description="Single vulnerability, update, or poisoning can propagate across multiple services simultaneously."
    )


class ReassessmentTriggersInput(BaseModel):
    """Event & time-based triggers requiring immediate re-assessment."""

    model_or_version_changed: bool = False
    new_data_sources_added: bool = False
    customer_or_channel_expanded: bool = False
    output_delivery_changed: bool = False
    vendor_base_model_changed: bool = False
    drift_threshold_breached: bool = False
    last_assessed_date: date | None = None
    expiry_months: int = 12


class AIServiceProfile(BaseModel):
    """Metadata describing the financial AI service under evaluation."""

    usecase_id: str = Field(..., examples=["AI-BNK-001"])
    name: str
    sector: FinancialSector
    ai_type: AIType
    owner_department: str = "AI Business Division"
    description: str = ""
    weight_override_approved_by: str | None = Field(
        default=None,
        description="Committee approval reference required if default 20/30/20/30 weights are modified before scoring.",
    )


class RiskAssessmentInput(BaseModel):
    """Complete input payload for K-FAIR risk assessment."""

    service: AIServiceProfile
    items: list[RiskItemAssessment]
    high_impact: HighImpactInput = Field(default_factory=HighImpactInput)
    stability_triggers: StabilityTriggersInput = Field(default_factory=StabilityTriggersInput)
    reassessment_triggers: ReassessmentTriggersInput = Field(default_factory=ReassessmentTriggersInput)


class RiskAssessmentResult(BaseModel):
    """Comprehensive output of the K-FAIR Risk Assessment Engine."""

    service: AIServiceProfile
    inherent_total: float
    residual_total: float
    mitigation_reduction: float
    principle_breakdown: dict[str, dict[str, float]]
    item_results: list[dict[str, Any]]
    base_tier: RiskTier
    final_tier: RiskTier
    tier_overrides_applied: list[str]
    high_impact_result: HighImpactResult
    active_stability_triggers: list[dict[str, str]]
    active_reassessment_triggers: list[str]
    required_controls: list[str]
    recommended_human_oversight: str
    judgment_audit_flags: list[str]


class CalibrationItemComparison(BaseModel):
    """Per-item comparison between 1st-line (business) and 2nd-line (risk org) evaluations."""

    item_id: str
    name_ko: str
    first_line_residual: float
    second_line_residual: float
    total_gap: float
    interpretation_gap: float
    mitigation_recognition_gap: float
    dominant_cause: str


class ValidationGapReport(BaseModel):
    """2-Line calibration report decomposing business vs risk-org scoring discrepancies."""

    usecase_id: str
    first_line_total: float
    second_line_total: float
    total_score_gap: float
    first_line_tier: RiskTier
    second_line_tier: RiskTier
    tier_mismatch: bool
    interpretation_gap_sum: float
    mitigation_gap_sum: float
    item_comparisons: list[CalibrationItemComparison]
    calibration_recommendations: list[str]


class CellStatus(str, Enum):
    READY = "READY"
    MISSING = "MISSING"
    PARTIAL = "PARTIAL"
    NOT_APPLICABLE = "N/A"


class MatrixCellInput(BaseModel):
    layer: KFairLayer
    stage: LifecycleStage
    status: CellStatus = CellStatus.MISSING
    owner: str = ""
    evidence: str = ""
    is_inferred: bool = False
    notes: str = ""


class MatrixGapReport(BaseModel):
    usecase_id: str
    total_cells: int = 30
    applicable_cells: int
    ready_cells: int
    partial_cells: int
    missing_cells: int
    readiness_pct: float
    pre_launch_blockers: list[dict[str, Any]]
    post_launch_60d_items: list[dict[str, Any]]
    inferred_cells: list[str]
    recommendation: str
    committee_resolution_draft: list[str]
    grid: list[dict[str, Any]]


class ThirdPartyEntry(BaseModel):
    usecase_id: str
    component_id: str
    vendor_name: str
    service_name: str
    criticality: str = "HIGH"  # CRITICAL, HIGH, MEDIUM, LOW
    data_region: str = "ap-northeast-2"
    subprocessors_known: bool = True
    subprocessors: list[str] = Field(default_factory=list)
    audit_right_in_contract: bool = True
    exit_clause_defined: bool = True


class BOMComponent(BaseModel):
    usecase_id: str
    component_id: str
    component_type: str  # foundation_model, embedding, vector_db, guardrail, rag_store, cloud, library
    provider: str
    model_family: str
    exact_version: str
    uses_mutable_alias: bool = False  # e.g., ":latest"
    cloud_region: str = "ap-northeast-2"
    control_plane_id: str = ""
    data_lineage_documented: bool = True
    fallback_component_id: str | None = None
    fallback_drilled_recently: bool = False
    fallback_verification_criteria_defined: bool = False


class OperationalBaselineEntry(BaseModel):
    usecase_id: str
    component_id: str
    active_version: str
    prompt_policy_version: str = "v1.0"
    rag_index_version: str = "v1.0"
    immutable_log_enabled: bool = True
    required_log_fields_pct: float = Field(default=100.0, ge=0.0, le=100.0)


class SupplyChainInput(BaseModel):
    third_party_registry: list[ThirdPartyEntry] = Field(default_factory=list)
    bom_components: list[BOMComponent] = Field(default_factory=list)
    operational_baselines: list[OperationalBaselineEntry] = Field(default_factory=list)


class SupplyChainRiskReport(BaseModel):
    reconciliation_findings: list[dict[str, str]]
    common_cause_clusters: list[dict[str, Any]]
    single_points_of_failure: list[dict[str, Any]]
    mutable_alias_violations: list[str]
    unverified_backups: list[dict[str, Any]]
    kris: dict[str, Any]
    resilience_drill_scenarios: list[dict[str, str]]


class MaturityLayerInput(BaseModel):
    layer: KFairLayer
    claimed_level: int = Field(ge=1, le=5)
    evidences: list[str] = Field(default_factory=list)


class MaturityInput(BaseModel):
    organization_name: str = "Sample Financial Group"
    layers: list[MaturityLayerInput]
    include_agentic_extension: bool = False


class MaturityReport(BaseModel):
    organization_name: str
    layer_results: list[dict[str, Any]]
    effective_level: int
    effective_level_name: str
    weakest_layers: list[str]
    evidence_debt_warnings: list[str]
    roadmap_18m: list[dict[str, Any]]
    board_kris: list[dict[str, Any]]
    board_3slide_pack: list[dict[str, Any]]
