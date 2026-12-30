use tracing_subscriber::{EnvFilter, fmt};

pub fn init_logger() {
    let _ = fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .try_init();
}
