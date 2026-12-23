# Contributing to K-FAIR

Thank you for your interest in contributing to **K-FAIR**!

## Development Setup

```bash
git clone https://github.com/ohhyeongeun/kfair.git
cd kfair
pip install -e ".[dev]"
```

## Running Tests & Linters

```bash
ruff check src tests
pytest -v
```

## Guidelines
- Keep framework crosswalk entries version-dated and grounded in official public standards (NIST AI RMF, ISO/IEC 42001/23894/42005, FSB/BIS/IMF, Federal Reserve SR 26-2, Korea AI Basic Act, FSC/FSS guidelines).
- Add unit tests for every new scoring rule, crosswalk row, sector playbook, or CLI/API endpoint.
- Do not commit proprietary internal company data or copyrighted third-party documents.
