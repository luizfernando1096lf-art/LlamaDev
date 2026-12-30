pub struct TokenEstimator;

impl TokenEstimator {
    pub fn estimate(text: &str) -> usize {
        text.len() / 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimate_empty() {
        assert_eq!(TokenEstimator::estimate(""), 0);
    }

    #[test]
    fn test_estimate_short() {
        assert_eq!(TokenEstimator::estimate("abcd"), 1);
    }

    #[test]
    fn test_estimate_long() {
        assert_eq!(TokenEstimator::estimate(&"a".repeat(400)), 100);
    }
}
