//! K-FAIR CLI entrypoint and monotonic weighted risk-scoring helper.

use std::process::ExitCode;

pub use kfair_rs::models::RiskTier;

#[allow(dead_code)]
pub fn score_and_classify(dims: &[f64; 6], weights: &[f64; 6]) -> (f64, RiskTier) {
    let mut num = 0.0;
    let mut den = 0.0;
    for i in 0..6 {
        num += dims[i].clamp(0.0, 100.0) * weights[i];
        den += weights[i];
    }
    let score = if den > 0.0 {
        (num / den).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let tier = kfair_rs::engines::scoring::score_to_tier(score);
    (score, tier)
}

fn main() -> ExitCode {
    match kfair_rs::cli::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_monotonic_tiers() {
        let w = [1.0; 6];
        assert_eq!(score_and_classify(&[0.0; 6], &w).1, RiskTier::Low);
        assert_eq!(score_and_classify(&[24.99; 6], &w).1, RiskTier::Low);
        assert_eq!(score_and_classify(&[25.0; 6], &w).1, RiskTier::Medium);
        assert_eq!(score_and_classify(&[49.99; 6], &w).1, RiskTier::Medium);
        assert_eq!(score_and_classify(&[50.0; 6], &w).1, RiskTier::High);
        assert_eq!(score_and_classify(&[74.99; 6], &w).1, RiskTier::High);
        assert_eq!(score_and_classify(&[75.0; 6], &w).1, RiskTier::Critical);
        assert_eq!(score_and_classify(&[100.0; 6], &w).1, RiskTier::Critical);
    }
}
