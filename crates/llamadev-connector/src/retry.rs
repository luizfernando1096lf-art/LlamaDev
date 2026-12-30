pub struct RetryPolicy {
    pub max_retries: u32,
    pub base_delay_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay_ms: 100,
        }
    }
}

impl RetryPolicy {
    pub fn delay_for_attempt(&self, attempt: u32) -> std::time::Duration {
        let exp = 2u64.checked_pow(attempt).unwrap_or(u64::MAX);
        let delay = self
            .base_delay_ms
            .checked_mul(exp)
            .unwrap_or(30_000)
            .min(30_000);
        // Add small jitter (0-10%) to avoid thundering herd, pseudo-random via attempt
        let jitter = (delay as f64 * 0.1 * ((attempt as f64 * 0.6180339887).fract())) as u64;
        std::time::Duration::from_millis(delay + jitter)
    }
}
