//! Core domain models for the K-FAIR Financial AI Risk Framework.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use chrono::NaiveDate;
use serde::{Deserialize, Deserializer, Serialize};

/// Round a floating-point value to `decimals` decimal places.
pub fn round_dp(val: f64, decimals: u32) -> f64 {
    let factor = 10_f64.powi(decimals as i32);
    (val * factor).round() / factor
}

/// Five structural layers of the K-FAIR framework.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum KFairLayer {
    L1,
    L2,
    L3,
    L4,
    L5,
}

impl KFairLayer {
    pub const ALL: [KFairLayer; 5] = [
        KFairLayer::L1,
        KFairLayer::L2,
        KFairLayer::L3,
        KFairLayer::L4,
        KFairLayer::L5,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            KFairLayer::L1 => "L1",
            KFairLayer::L2 => "L2",
            KFairLayer::L3 => "L3",
            KFairLayer::L4 => "L4",
            KFairLayer::L5 => "L5",
        }
    }
}

impl fmt::Display for KFairLayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Six AI lifecycle stages forming the horizontal axis of the 5x6 matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LifecycleStage {
    #[serde(rename = "S1")]
    S1Planning,
    #[serde(rename = "S2")]
    S2Data,
    #[serde(rename = "S3")]
    S3Development,
    #[serde(rename = "S4")]
    S4Implementation,
    #[serde(rename = "S5")]
    S5Operation,
    #[serde(rename = "S6")]
    S6Retirement,
}

impl LifecycleStage {
    pub const ALL: [LifecycleStage; 6] = [
        LifecycleStage::S1Planning,
        LifecycleStage::S2Data,
        LifecycleStage::S3Development,
        LifecycleStage::S4Implementation,
        LifecycleStage::S5Operation,
        LifecycleStage::S6Retirement,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            LifecycleStage::S1Planning => "S1",
            LifecycleStage::S2Data => "S2",
            LifecycleStage::S3Development => "S3",
            LifecycleStage::S4Implementation => "S4",
            LifecycleStage::S5Operation => "S5",
            LifecycleStage::S6Retirement => "S6",
        }
    }
}

impl fmt::Display for LifecycleStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Four risk tiers governed by the 25/50/75 thresholds and override rules.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "UPPERCASE")]
pub enum RiskTier {
    #[value(name = "LOW")]
    Low,
    #[value(name = "MEDIUM")]
    Medium,
    #[value(name = "HIGH")]
    High,
    #[value(name = "CRITICAL")]
    Critical,
}

impl RiskTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            RiskTier::Low => "LOW",
            RiskTier::Medium => "MEDIUM",
            RiskTier::High => "HIGH",
            RiskTier::Critical => "CRITICAL",
        }
    }

    pub fn rank(&self) -> u8 {
        match self {
            RiskTier::Low => 0,
            RiskTier::Medium => 1,
            RiskTier::High => 2,
            RiskTier::Critical => 3,
        }
    }
}

impl fmt::Display for RiskTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// AI modality / operational paradigm for tailored control testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum AIType {
    #[value(name = "predictive")]
    Predictive,
    #[value(name = "generative")]
    Generative,
    #[value(name = "agentic")]
    Agentic,
    #[value(name = "physical")]
    Physical,
    #[value(name = "third_party")]
    ThirdParty,
}

impl AIType {
    pub const ALL: [AIType; 5] = [
        AIType::Predictive,
        AIType::Generative,
        AIType::Agentic,
        AIType::Physical,
        AIType::ThirdParty,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            AIType::Predictive => "predictive",
            AIType::Generative => "generative",
            AIType::Agentic => "agentic",
            AIType::Physical => "physical",
            AIType::ThirdParty => "third_party",
        }
    }
}

impl fmt::Display for AIType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Twelve financial sectors covered by K-FAIR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinancialSector {
    Banking,
    CardCredit,
    Securities,
    AssetManagement,
    Insurance,
    VirtualAsset,
    DigitalBankFintech,
    CapitalLease,
    RealEstatePf,
    Fmi,
    SuptechRegulator,
    GenaiAgentCross,
}

impl FinancialSector {
    pub const ALL: [FinancialSector; 12] = [
        FinancialSector::Banking,
        FinancialSector::CardCredit,
        FinancialSector::Securities,
        FinancialSector::AssetManagement,
        FinancialSector::Insurance,
        FinancialSector::VirtualAsset,
        FinancialSector::DigitalBankFintech,
        FinancialSector::CapitalLease,
        FinancialSector::RealEstatePf,
        FinancialSector::Fmi,
        FinancialSector::SuptechRegulator,
        FinancialSector::GenaiAgentCross,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            FinancialSector::Banking => "banking",
            FinancialSector::CardCredit => "card_credit",
            FinancialSector::Securities => "securities",
            FinancialSector::AssetManagement => "asset_management",
            FinancialSector::Insurance => "insurance",
            FinancialSector::VirtualAsset => "virtual_asset",
            FinancialSector::DigitalBankFintech => "digital_bank_fintech",
            FinancialSector::CapitalLease => "capital_lease",
            FinancialSector::RealEstatePf => "real_estate_pf",
            FinancialSector::Fmi => "fmi",
            FinancialSector::SuptechRegulator => "suptech_regulator",
            FinancialSector::GenaiAgentCross => "genai_agent_cross",
        }
    }
}

impl fmt::Display for FinancialSector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for FinancialSector {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "banking" => Ok(Self::Banking),
            "card_credit" => Ok(Self::CardCredit),
            "securities" => Ok(Self::Securities),
            "asset_management" => Ok(Self::AssetManagement),
            "insurance" => Ok(Self::Insurance),
            "virtual_asset" => Ok(Self::VirtualAsset),
            "digital_bank_fintech" => Ok(Self::DigitalBankFintech),
            "capital_lease" => Ok(Self::CapitalLease),
            "real_estate_pf" => Ok(Self::RealEstatePf),
            "fmi" => Ok(Self::Fmi),
            "suptech_regulator" => Ok(Self::SuptechRegulator),
            "genai_agent_cross" => Ok(Self::GenaiAgentCross),
            other => Err(format!(
                "Unknown financial sector '{}'. Valid sectors: {}",
                other,
                Self::ALL
                    .iter()
                    .map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }
}

/// Operator classification under Korea AI Basic Act.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderRole {
    Developer,
    Deployer,
    Both,
    InternalOnly,
}

impl ProviderRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderRole::Developer => "developer",
            ProviderRole::Deployer => "deployer",
            ProviderRole::Both => "both",
            ProviderRole::InternalOnly => "internal_only",
        }
    }
}

impl fmt::Display for ProviderRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Pre-defined evidence-based mitigation recognition levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RecognitionLevel {
    None,
    Documented,
    Piloted,
    Operated,
    Verified,
}

impl RecognitionLevel {
    pub fn rate(&self) -> f64 {
        match self {
            RecognitionLevel::None => 0.0,
            RecognitionLevel::Documented => 0.2,
            RecognitionLevel::Piloted => 0.5,
            RecognitionLevel::Operated => 0.8,
            RecognitionLevel::Verified => 1.0,
        }
    }
}

/// Four quantitative scoring principles (summing to 100 points by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrincipleKey {
    Legality,
    Reliability,
    GoodFaith,
    Security,
}

impl PrincipleKey {
    pub const ALL: [PrincipleKey; 4] = [
        PrincipleKey::Legality,
        PrincipleKey::Reliability,
        PrincipleKey::GoodFaith,
        PrincipleKey::Security,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            PrincipleKey::Legality => "legality",
            PrincipleKey::Reliability => "reliability",
            PrincipleKey::GoodFaith => "good_faith",
            PrincipleKey::Security => "security",
        }
    }
}

impl fmt::Display for PrincipleKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

fn default_exposure_ratio() -> f64 {
    1.0
}

/// Reject non-finite or out-of-range risk-item numbers, mirroring the Python
/// `RiskItemAssessment` bounds (`max_weight` 0..=100, ratios 0..=1). Without
/// this, e.g. `mitigation_rate: 50` (a percentage, not a ratio) would score a
/// negative residual and could classify a high-risk service as LOW.
fn check_risk_item_bound(field: &str, value: f64, max: f64) -> Result<f64, String> {
    if !value.is_finite() || !(0.0..=max).contains(&value) {
        return Err(format!(
            "{field} must be a finite number between 0 and {max}, got {value}"
        ));
    }
    Ok(value)
}

fn deserialize_bounded<'de, D>(deserializer: D, field: &str, max: f64) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = f64::deserialize(deserializer)?;
    check_risk_item_bound(field, value, max).map_err(serde::de::Error::custom)
}

fn deserialize_max_weight<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_bounded(deserializer, "max_weight", 100.0)
}

fn deserialize_exposure_ratio<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_bounded(deserializer, "exposure_ratio", 1.0)
}

fn deserialize_mitigation_rate<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_bounded(deserializer, "mitigation_rate", 1.0)
}

fn default_owner_department() -> String {
    "AI Business Division".to_string()
}

fn default_true() -> bool {
    true
}

fn default_expiry_months() -> i64 {
    12
}

fn default_criticality() -> String {
    "HIGH".to_string()
}

fn default_region() -> String {
    "ap-northeast-2".to_string()
}

fn default_v1() -> String {
    "v1.0".to_string()
}

fn default_log_pct() -> f64 {
    100.0
}

fn default_org_name() -> String {
    "Sample Financial Group".to_string()
}

/// Evaluation of one of the 16 K-FAIR quantitative risk items.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskItemAssessment {
    pub item_id: String,
    pub principle: PrincipleKey,
    pub name_ko: String,
    pub name_en: String,
    #[serde(deserialize_with = "deserialize_max_weight")]
    pub max_weight: f64,
    #[serde(
        default = "default_exposure_ratio",
        deserialize_with = "deserialize_exposure_ratio"
    )]
    pub exposure_ratio: f64,
    #[serde(default, deserialize_with = "deserialize_mitigation_rate")]
    pub mitigation_rate: f64,
    #[serde(default)]
    pub recognition_level: Option<RecognitionLevel>,
    #[serde(default)]
    pub mitigation_plan: String,
    #[serde(default)]
    pub evidence_ref: String,
    #[serde(default)]
    pub judgment_note: String,
}

impl RiskItemAssessment {
    /// Validate numeric bounds for programmatically constructed items, which
    /// bypass the `deserialize_with` checks applied to JSON/YAML input.
    pub fn validate(&self) -> Result<(), String> {
        check_risk_item_bound("max_weight", self.max_weight, 100.0)
            .map_err(|e| format!("item {}: {e}", self.item_id))?;
        check_risk_item_bound("exposure_ratio", self.exposure_ratio, 1.0)
            .map_err(|e| format!("item {}: {e}", self.item_id))?;
        check_risk_item_bound("mitigation_rate", self.mitigation_rate, 1.0)
            .map_err(|e| format!("item {}: {e}", self.item_id))?;
        Ok(())
    }

    pub fn inherent_score(&self) -> f64 {
        round_dp(self.max_weight * self.exposure_ratio, 2)
    }

    pub fn effective_mitigation(&self) -> f64 {
        if let Some(level) = self.recognition_level {
            if self.mitigation_rate == 0.0 {
                return level.rate();
            }
        }
        self.mitigation_rate
    }

    pub fn residual_score(&self) -> f64 {
        round_dp(
            self.inherent_score() * (1.0 - self.effective_mitigation()),
            2,
        )
    }
}

/// Inputs for Korea AI Basic Act Role & 2-Stage High-Impact AI determination.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighImpactInput {
    #[serde(default = "default_true")]
    pub customer_facing: bool,
    #[serde(default)]
    pub developed_in_house_or_commissioned: bool,
    #[serde(default)]
    pub large_scale_training_or_arch_change: bool,
    #[serde(default)]
    pub major_functional_modification: bool,
    #[serde(default)]
    pub in_statutory_domain: bool,
    #[serde(default)]
    pub ai_dependency_high: bool,
    #[serde(default)]
    pub uses_sensitive_or_proxy_data: bool,
    #[serde(default)]
    pub broad_impact_or_high_frequency: bool,
    #[serde(default)]
    pub covered_by_credit_info_act: bool,
    #[serde(default)]
    pub covered_by_fcp_act: bool,
}

impl Default for HighImpactInput {
    fn default() -> Self {
        Self {
            customer_facing: true,
            developed_in_house_or_commissioned: false,
            large_scale_training_or_arch_change: false,
            major_functional_modification: false,
            in_statutory_domain: false,
            ai_dependency_high: false,
            uses_sensitive_or_proxy_data: false,
            broad_impact_or_high_frequency: false,
            covered_by_credit_info_act: false,
            covered_by_fcp_act: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatutoryObligation {
    pub id: String,
    pub title: String,
    pub detail: String,
}

/// Output of Korea AI Basic Act operator & High-Impact AI evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighImpactResult {
    pub provider_role: ProviderRole,
    pub is_high_impact: bool,
    pub stage1_domain_match: bool,
    pub stage2_substantive_factors: Vec<String>,
    pub statutory_obligations: Vec<StatutoryObligation>,
    pub sector_law_substitutions: Vec<String>,
    pub compliance_warning: String,
}

/// Six L5 qualitative financial stability triggers (score-independent veto).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StabilityTriggersInput {
    #[serde(default)]
    pub critical_function_linked: bool,
    #[serde(default)]
    pub shared_foundation_or_cloud: bool,
    #[serde(default)]
    pub market_herding_or_correlation: bool,
    #[serde(default)]
    pub irreversible_high_speed: bool,
    #[serde(default)]
    pub low_substitutability: bool,
    #[serde(default)]
    pub cascading_attack_or_error: bool,
}

/// Event & time-based triggers requiring immediate re-assessment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReassessmentTriggersInput {
    #[serde(default)]
    pub model_or_version_changed: bool,
    #[serde(default)]
    pub new_data_sources_added: bool,
    #[serde(default)]
    pub customer_or_channel_expanded: bool,
    #[serde(default)]
    pub output_delivery_changed: bool,
    #[serde(default)]
    pub vendor_base_model_changed: bool,
    #[serde(default)]
    pub drift_threshold_breached: bool,
    #[serde(default)]
    pub last_assessed_date: Option<NaiveDate>,
    #[serde(default = "default_expiry_months")]
    pub expiry_months: i64,
}

impl Default for ReassessmentTriggersInput {
    fn default() -> Self {
        Self {
            model_or_version_changed: false,
            new_data_sources_added: false,
            customer_or_channel_expanded: false,
            output_delivery_changed: false,
            vendor_base_model_changed: false,
            drift_threshold_breached: false,
            last_assessed_date: None,
            expiry_months: 12,
        }
    }
}

/// Metadata describing the financial AI service under evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIServiceProfile {
    pub usecase_id: String,
    pub name: String,
    pub sector: FinancialSector,
    pub ai_type: AIType,
    #[serde(default = "default_owner_department")]
    pub owner_department: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub weight_override_approved_by: Option<String>,
}

/// Complete input payload for K-FAIR risk assessment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessmentInput {
    pub service: AIServiceProfile,
    pub items: Vec<RiskItemAssessment>,
    #[serde(default)]
    pub high_impact: HighImpactInput,
    #[serde(default)]
    pub stability_triggers: StabilityTriggersInput,
    #[serde(default)]
    pub reassessment_triggers: ReassessmentTriggersInput,
}

impl RiskAssessmentInput {
    /// Validate every risk item's numeric bounds before scoring. Callers that
    /// build inputs in code (rather than deserializing them) should run this
    /// first; the CLI does so in `load_assessment_input`.
    pub fn validate(&self) -> Result<(), String> {
        for item in &self.items {
            item.validate()?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrincipleBreakdown {
    pub max_weight: f64,
    pub inherent: f64,
    pub residual: f64,
    pub mitigation_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemAssessmentOutput {
    pub item_id: String,
    pub principle: String,
    pub name_ko: String,
    pub name_en: String,
    pub max_weight: f64,
    pub exposure_ratio: f64,
    pub inherent_score: f64,
    pub mitigation_rate: f64,
    pub residual_score: f64,
    pub evidence_ref: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveStabilityTrigger {
    pub trigger: String,
    pub name: String,
    pub action: String,
}

/// Comprehensive output of the K-FAIR Risk Assessment Engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessmentResult {
    pub service: AIServiceProfile,
    pub inherent_total: f64,
    pub residual_total: f64,
    pub mitigation_reduction: f64,
    pub principle_breakdown: BTreeMap<String, PrincipleBreakdown>,
    pub item_results: Vec<ItemAssessmentOutput>,
    pub base_tier: RiskTier,
    pub final_tier: RiskTier,
    pub tier_overrides_applied: Vec<String>,
    pub high_impact_result: HighImpactResult,
    pub active_stability_triggers: Vec<ActiveStabilityTrigger>,
    pub active_reassessment_triggers: Vec<String>,
    pub required_controls: Vec<String>,
    pub recommended_human_oversight: String,
    pub judgment_audit_flags: Vec<String>,
}

/// Per-item comparison between 1st-line (business) and 2nd-line (risk org) evaluations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationItemComparison {
    pub item_id: String,
    pub name_ko: String,
    pub first_line_residual: f64,
    pub second_line_residual: f64,
    pub total_gap: f64,
    pub interpretation_gap: f64,
    pub mitigation_recognition_gap: f64,
    pub dominant_cause: String,
}

/// 2-Line calibration report decomposing business vs risk-org scoring discrepancies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationGapReport {
    pub usecase_id: String,
    pub first_line_total: f64,
    pub second_line_total: f64,
    pub total_score_gap: f64,
    pub first_line_tier: RiskTier,
    pub second_line_tier: RiskTier,
    pub tier_mismatch: bool,
    pub interpretation_gap_sum: f64,
    pub mitigation_gap_sum: f64,
    pub item_comparisons: Vec<CalibrationItemComparison>,
    pub calibration_recommendations: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CellStatus {
    #[serde(rename = "READY")]
    Ready,
    #[serde(rename = "MISSING")]
    Missing,
    #[serde(rename = "PARTIAL")]
    Partial,
    #[serde(rename = "N/A")]
    NotApplicable,
}

impl CellStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            CellStatus::Ready => "READY",
            CellStatus::Missing => "MISSING",
            CellStatus::Partial => "PARTIAL",
            CellStatus::NotApplicable => "N/A",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixCellInput {
    pub layer: KFairLayer,
    pub stage: LifecycleStage,
    #[serde(default = "default_missing_cell")]
    pub status: CellStatus,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub evidence: String,
    #[serde(default)]
    pub is_inferred: bool,
    #[serde(default)]
    pub notes: String,
}

fn default_missing_cell() -> CellStatus {
    CellStatus::Missing
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixGapItem {
    pub coord: String,
    pub layer: String,
    pub stage: String,
    pub stage_label: String,
    pub status: String,
    pub activity: String,
    pub recommended_owner: String,
    pub expected_evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixGridCell {
    pub coord: String,
    pub layer: String,
    pub layer_name: String,
    pub stage: String,
    pub stage_label: String,
    pub status: String,
    pub pre_launch_mandatory: bool,
    pub activity: String,
    pub owner: String,
    pub evidence: String,
    pub expected_evidence: String,
    pub is_inferred: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixGapReport {
    pub usecase_id: String,
    pub total_cells: usize,
    pub applicable_cells: usize,
    pub ready_cells: usize,
    pub partial_cells: usize,
    pub missing_cells: usize,
    pub readiness_pct: f64,
    pub pre_launch_blockers: Vec<MatrixGapItem>,
    pub post_launch_60d_items: Vec<MatrixGapItem>,
    pub inferred_cells: Vec<String>,
    pub recommendation: String,
    pub committee_resolution_draft: Vec<String>,
    pub grid: Vec<MatrixGridCell>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThirdPartyEntry {
    pub usecase_id: String,
    pub component_id: String,
    pub vendor_name: String,
    pub service_name: String,
    #[serde(default = "default_criticality")]
    pub criticality: String,
    #[serde(default = "default_region")]
    pub data_region: String,
    #[serde(default = "default_true")]
    pub subprocessors_known: bool,
    #[serde(default)]
    pub subprocessors: Vec<String>,
    #[serde(default = "default_true")]
    pub audit_right_in_contract: bool,
    #[serde(default = "default_true")]
    pub exit_clause_defined: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BOMComponent {
    pub usecase_id: String,
    pub component_id: String,
    pub component_type: String,
    pub provider: String,
    pub model_family: String,
    pub exact_version: String,
    #[serde(default)]
    pub uses_mutable_alias: bool,
    #[serde(default = "default_region")]
    pub cloud_region: String,
    #[serde(default)]
    pub control_plane_id: String,
    #[serde(default = "default_true")]
    pub data_lineage_documented: bool,
    #[serde(default)]
    pub fallback_component_id: Option<String>,
    #[serde(default)]
    pub fallback_drilled_recently: bool,
    #[serde(default)]
    pub fallback_verification_criteria_defined: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalBaselineEntry {
    pub usecase_id: String,
    pub component_id: String,
    pub active_version: String,
    #[serde(default = "default_v1")]
    pub prompt_policy_version: String,
    #[serde(default = "default_v1")]
    pub rag_index_version: String,
    #[serde(default = "default_true")]
    pub immutable_log_enabled: bool,
    #[serde(default = "default_log_pct")]
    pub required_log_fields_pct: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SupplyChainInput {
    #[serde(default)]
    pub third_party_registry: Vec<ThirdPartyEntry>,
    #[serde(default)]
    pub bom_components: Vec<BOMComponent>,
    #[serde(default)]
    pub operational_baselines: Vec<OperationalBaselineEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconciliationFinding {
    pub usecase_id: String,
    pub component_id: String,
    pub category: String,
    pub severity: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommonCauseCluster {
    pub common_cause: String,
    pub affected_usecases: Vec<String>,
    pub usecase_count: usize,
    pub concentration_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnverifiedBackup {
    pub usecase_id: String,
    pub component_id: String,
    pub missing_requirements: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplyChainKris {
    pub subprocessor_unknown_rate_pct: f64,
    pub max_common_cause_concentration_pct: f64,
    pub mutable_alias_rate_pct: f64,
    pub unverified_backup_rate_pct: f64,
    pub avg_log_completeness_pct: f64,
    pub reconciliation_gap_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResilienceDrillScenario {
    pub scenario_id: String,
    pub title: String,
    pub injection: String,
    pub controls_tested: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplyChainRiskReport {
    pub reconciliation_findings: Vec<ReconciliationFinding>,
    pub common_cause_clusters: Vec<CommonCauseCluster>,
    pub single_points_of_failure: Vec<CommonCauseCluster>,
    pub mutable_alias_violations: Vec<String>,
    pub unverified_backups: Vec<UnverifiedBackup>,
    pub kris: SupplyChainKris,
    pub resilience_drill_scenarios: Vec<ResilienceDrillScenario>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaturityLayerInput {
    pub layer: KFairLayer,
    pub claimed_level: u8,
    #[serde(default)]
    pub evidences: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaturityInput {
    #[serde(default = "default_org_name")]
    pub organization_name: String,
    pub layers: Vec<MaturityLayerInput>,
    #[serde(default)]
    pub include_agentic_extension: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaturityLayerResult {
    pub layer: String,
    pub claimed_level: u8,
    pub verified_level: u8,
    pub level_name: String,
    pub evidence_count: usize,
    pub evidences: Vec<String>,
    pub downgraded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoadmapPhase {
    pub phase: String,
    pub theme: String,
    pub temple_layers: Vec<String>,
    pub milestones: Vec<String>,
    pub board_checkpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardKri {
    pub kri_id: String,
    pub layer: String,
    pub name: String,
    pub threshold: String,
    pub board_question: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardSlide {
    pub slide: u8,
    pub title: String,
    pub key_message: String,
    pub bullets: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaturityReport {
    pub organization_name: String,
    pub layer_results: Vec<MaturityLayerResult>,
    pub effective_level: u8,
    pub effective_level_name: String,
    pub weakest_layers: Vec<String>,
    pub evidence_debt_warnings: Vec<String>,
    pub roadmap_18m: Vec<RoadmapPhase>,
    pub board_kris: Vec<BoardKri>,
    pub board_3slide_pack: Vec<BoardSlide>,
}
