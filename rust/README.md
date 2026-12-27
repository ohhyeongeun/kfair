# kfair-rs (`kfair` Rust CLI)

High-performance Rust port of the **K-FAIR (Korea Financial AI Risk Framework Engine)** CLI and core risk/governance analytical engines.

## Features

- **L1 · High-Impact AI & Operator Classifier**: 3-gate Korea AI Basic Act operator role classification (`developer`, `deployer`, `both`, `internal_only`) and 2-stage High-Impact AI determination with Credit Information Act / FCP Act substitution mapping.
- **L3 · 100-Pt Quantitative Risk Scoring Engine**: 4 principles (Legality 20 / Reliability 30 / Good Faith 20 / Security 30, 16 items), inherent × `(1 - mitigation_rate)` residual math, 25/50/75 tier cutoffs, 3 score-independent override rules, and Rayon-powered parallel batch evaluation.
- **L3 · 1st-Line vs 2nd-Line Calibration**: Exact additive Shapley-style decomposition into Item Interpretation Gap vs Mitigation Recognition Gap.
- **5×6 K-FAIR Matrix Gap Analyzer & AI Risk Temple**: 30-cell (`L1–L5 × S1–S6`) readiness tracker, pre-launch blockers vs 60-day remediation items, and committee resolution drafting.
- **Multi-Framework Bidirectional Crosswalk**: Instant lookup across FSC 7 Principles, Korea AI Basic Act, NIST AI RMF 1.0, ISO/IEC 42001/23894/42005, OECD, EU AI Act, FSB/BIS/IMF, and Fed SR 26-2.
- **12 Financial Sector Playbooks**: Banking, Card/Credit, Securities, Asset Management, Insurance, Virtual Assets, Digital Bank/FinTech, Capital/Lease, Real Estate/PF, FMI, SupTech/Regulator, and Cross-Sector GenAI/Agents.
- **L5 · AI/ML-BOM & 3-Ledger Reconciler**: Reconciles Third-Party Registry, AI/ML-BOM, and Operational Baseline; detects shadow components, baseline drift, unknown subprocessors, mutable aliases (`:latest`), SPOFs, unverified backups, L5 KRIs, and 6 resilience drill scenarios.
- **Operational Assurance & Audit Sampling**: 5-layer evidence catalog, 5 AI-type control test playbooks, and 4-mode hybrid sampling calculator.
- **Maturity, 18M Roadmap & Board 12-KRI Pack**: Evidence-gated weakest-link (`min(L1..L5)`) maturity diagnosis, 4-phase 18-month roadmap, 12 Board KRIs, and 3-slide executive briefing pack.
- **Multi-Format Export**: Formatted multi-sheet Excel (`.xlsx`), Markdown (`.md`), standalone HTML (`.html`), and JSON (`.json`) with SHA-256 integrity digests.

## Build & Test

```bash
cd rust
cargo test --all-targets
cargo build --release
```

## Usage

```bash
# Quantitative risk assessment (preset, YAML/JSON file, or parallel batch)
kfair assess --preset bank_credit
kfair assess --input ../examples/sample_service.yaml
kfair assess --all-presets

# 1st-line vs 2nd-line calibration
kfair calibrate

# 5x6 Matrix gap analysis & AI Risk Temple
kfair matrix
kfair temple

# Multi-framework crosswalk lookup
kfair crosswalk -q "MEASURE 2"
kfair crosswalk -q "FSB"

# 12 Financial sector playbooks
kfair sector
kfair sector banking

# L5 3-ledger AI/ML-BOM reconciler
kfair bom

# Operational assurance & 4-mode hybrid sampling plan
kfair audit --ai-type agentic --tier HIGH --population 25000

# Weakest-link maturity diagnosis & Board 12-KRI pack
kfair maturity

# Export reports (xlsx, md, html, json)
kfair export --preset bank_credit --format xlsx -o exports/bank_credit_kfair.xlsx
kfair export --preset bank_credit --format md -o exports/bank_credit_kfair.md
kfair export --preset bank_credit --format html -o exports/bank_credit_kfair.html
kfair export --preset bank_credit --format json -o exports/bank_credit_kfair.json
```
