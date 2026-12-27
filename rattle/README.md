# Rattle Formal Verification Pilot (`kfair`)

> **Disclaimer:** Uncompiled experimental stub following `anthropics/rattle` research-preview syntax.

## Verified Invariant Targets
- **Monotonic Risk Tier Classification (`classify_risk_tier`)**: Higher composite risk scores never downgrade governance tier (`0=LOW`, `1=MEDIUM`, `2=HIGH`, `3=CRITICAL`).
- **Score Bounds**: Weighted financial AI risk scores always clamp strictly to `0..=100`.
