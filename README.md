# K-FAIR — Open-Source Financial AI Risk Management & Governance Platform

[![CI](https://github.com/ohhyeongeun/kfair/actions/workflows/ci.yml/badge.svg)](https://github.com/ohhyeongeun/kfair/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Python 3.10+](https://img.shields.io/badge/python-3.10+-blue.svg)](https://www.python.org/downloads/)

**K-FAIR (Korea Financial AI Risk Framework Engine)** is an open-source Python CLI, REST API, and interactive RegTech Web Dashboard designed for financial institutions, CRO offices, compliance teams, model validators, and internal auditors to operationalize end-to-end Financial AI Risk Management.

> **Concept Lineage**: Built around the 5-Layer × 6-Lifecycle financial AI risk governance architecture (`L1 Values & Legality` → `L2 Governance & Inventory` → `L3 Risk Scoring & Tiering` → `L4 Execution Controls, XAI & AI Security` → `L5 Financial Stability & Third-Party Supply Chain`), aligning Korea's **AI Basic Act (인공지능기본법)**, **FSC Financial AI Guidelines**, and **FSS AI RMF** with global standards including **NIST AI RMF 1.0**, **ISO/IEC 42001 / 23894 / 42005**, **OECD AI Principles**, **EU AI Act**, **FSB / BIS / IMF**, and **Federal Reserve SR 26-2**.

---

## Key Capabilities

| Module | What It Does |
|---|---|
| **L1 · High-Impact AI & Operator Classifier** | 3-gate operator role classification (Developer / Deployer / Both / Internal) & 2-stage Korea AI Basic Act High-Impact AI determination with financial sector-law substitution mapping (신용정보법·금소법). |
| **L3 · 100-Pt Quantitative Risk Scoring Engine** | 4 quantitative principles (Legality 20 / Reliability 30 / Good Faith 20 / Security 30, 16 items), inherent × `(1 - mitigation_rate)` residual risk math, 25/50/75 tier cutoffs, and **3 score-independent override rules** (High-Impact auto-upgrade, L5 Financial Stability qualitative veto, Re-assessment & 12-month expiry triggers). |
| **L3 · 1st-Line vs 2nd-Line Calibration** | Exact additive decomposition of scoring discrepancies between Business Units (1st line) and Dedicated Risk Orgs (2nd line) into **Item Interpretation Gap** vs **Mitigation Recognition Gap**. |
| **5×6 K-FAIR Matrix Gap Analyzer** | Interactive 30-cell (`L1–L5 × S1–S6`) readiness tracker identifying pre-launch mandatory blockers vs 60-day post-launch remediation items and drafting AI Ethics Committee conditional approval resolutions. |
| **Multi-Framework Bidirectional Crosswalk** | Instant translator between FSC 7 Principles, K-FAIR L1–L5, Korea AI Basic Act, NIST AI RMF 1.0, ISO/IEC 42001/23894/42005, OECD, EU AI Act, FSB/BIS/IMF, and Fed SR 26-2. |
| **12 Financial Sector Playbooks** | Tailored regulatory overlays, failure modes, and control checklists across all 12 sectors: Banking, Card/Credit, Securities, Asset Management, Insurance, Virtual Assets, Digital Bank/FinTech, Capital/Lease, Real Estate/REITs/PF, FMI, SupTech/Regulator, and Cross-Sector GenAI/Agents. |
| **L5 · AI/ML-BOM & 3-Ledger Reconciler** | Reconciles Third-Party Registry ↔ AI/ML-BOM ↔ Operational Baseline to catch shadow components, unapproved baseline drift, unknown subprocessors, mutable aliases (`:latest`), common-cause single points of failure (SPOF), unverified backups, and L5 KRIs. |
| **Operational Assurance & Audit Sampling** | AI-type-specific control test matrices (Predictive, Generative, Agentic, Physical AI, Third-Party), 4-mode hybrid sampling calculator (Random / Risk-Stratified / Exception / Adversarial), and 5-layer minimum evidence catalog. |
| **Maturity, 18M Roadmap & Board 12-KRI Pack** | Evidence-gated 5-level maturity diagnosis applying the **Weakest-Link Rule** (`Effective Grade = min(L1..L5)`), 4-phase 18-month Temple-order roadmap, 12 Board KRIs with trigger questions, and 3-Slide Executive Briefing Pack. |
| **Reporting & Export** | One-click or CLI export to **formatted multi-sheet Excel (`.xlsx`)**, **Markdown (`.md`)**, and **JSON**. |

---

## Quick Start

### 1. Install

```bash
git clone https://github.com/ohhyeongeun/kfair.git
cd kfair
pip install -e ".[dev]"
```

### 2. Launch the Interactive Web Dashboard & REST API

```bash
kfair serve --host 127.0.0.1 --port 8000
```

Then open:
- **Web Dashboard**: `http://127.0.0.1:8000`
- **Swagger / OpenAPI Docs**: `http://127.0.0.1:8000/docs`

### 3. CLI Examples

```bash
# Run quantitative risk assessment (built-in preset or custom YAML/JSON)
kfair assess --preset bank_credit
kfair assess --input examples/sample_service.yaml

# Compare 1st-line vs 2nd-line scoring and decompose discrepancies
kfair calibrate

# Analyze K-FAIR 5x6 (30-cell) launch readiness & conditional approval draft
kfair matrix

# Bidirectional framework crosswalk lookup
kfair crosswalk -q "MEASURE 2"
kfair crosswalk -q "FSB"

# Inspect any of the 12 financial sectors
kfair sector
kfair sector banking

# Reconcile Third-Party Registry, AI/ML-BOM & Operational Baseline (L5)
kfair bom

# Generate AI-type audit control test & 4-mode hybrid sampling plan
kfair audit --ai-type agentic --tier HIGH --population 25000

# Run weakest-link maturity diagnosis, 18-month roadmap & Board 12-KRI pack
kfair maturity

# Export full multi-sheet Excel workbook (.xlsx), Markdown (.md), or JSON
kfair export --preset bank_credit --format xlsx -o exports/bank_credit_kfair.xlsx
```

---

## Project Structure

```text
kfair/
├── src/kfair/
│   ├── models.py               # Pydantic v2 domain models & schemas
│   ├── presets.py              # Realistic sample presets across sectors
│   ├── exporters.py            # Markdown, JSON & multi-sheet Excel (.xlsx) exporters
│   ├── cli.py                  # Rich CLI (`kfair`)
│   ├── engines/
│   │   ├── high_impact.py      # Korea AI Basic Act Role & High-Impact AI classifier
│   │   ├── scoring.py          # 100-pt quantitative scoring, 25/50/75 tiering & calibration
│   │   ├── matrix.py           # 5x6 (30-cell) Matrix Gap Analyzer & Temple diagnostics
│   │   ├── crosswalk.py        # Multi-framework bidirectional crosswalk translator
│   │   ├── sectors.py          # 12 Financial Sector risk profiles & control playbooks
│   │   ├── bom.py              # L5 3-Ledger Reconciler, AI/ML-BOM, SPOF & L5 KRIs
│   │   ├── audit.py            # Operational assurance, evidence & 4-mode sampling planner
│   │   └── maturity.py         # Evidence-gated weakest-link maturity, 18M roadmap & 12-KRI
│   └── web/
│       ├── app.py              # FastAPI REST API
│       └── static/index.html   # Self-contained interactive RegTech Web Dashboard
├── examples/
│   └── sample_service.yaml     # Custom YAML input example
├── tests/
│   ├── test_engines.py         # Unit tests for all analytical engines
│   └── test_api_and_cli.py     # API, CLI & exporter integration tests
└── .github/workflows/ci.yml    # GitHub Actions CI (ruff + pytest across Python 3.10-3.13)
```

---

## Disclaimer

This software provides structured risk-assessment workflows, quantitative scoring models, crosswalk mappings, and audit/governance templates for educational and operational support. Legal determinations (such as statutory High-Impact AI status or regulatory reporting obligations) must always be confirmed by qualified legal, compliance, and risk officers against the latest enacted statutes and supervisory guidance.

## License

MIT License — see [LICENSE](LICENSE).
