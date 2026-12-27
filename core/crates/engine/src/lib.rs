use std::sync::Arc;

use domain::{Brain, GitHost, Sandbox, Store};
use thiserror::Error;

/// Aborts the process when the `failpoints` feature is enabled and the
/// `FAILPOINT` environment variable matches `$name`.
#[cfg(feature = "failpoints")]
#[macro_export]
macro_rules! failpoint {
    ($name:expr) => {{
        let target: &str = $name;
        if std::env::var("FAILPOINT").ok().as_deref() == Some(target) {
            tracing::error!(failpoint = target, "failpoint triggered; aborting process");
            std::process::abort();
        }
    }};
}

/// No-op when compiled without the `failpoints` feature.
#[cfg(not(feature = "failpoints"))]
#[macro_export]
macro_rules! failpoint {
    ($name:expr) => {{
        let _ = $name;
    }};
}

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("store error: {0}")]
    Store(#[from] domain::StoreError),
    #[error("brain error: {0}")]
    Brain(#[from] domain::BrainError),
    #[error("sandbox error: {0}")]
    Sandbox(#[from] domain::SandboxError),
    #[error("githost error: {0}")]
    GitHost(#[from] domain::GitHostError),
}

/// Durable run execution engine (implemented in M1).
pub struct Engine {
    pub store: Arc<dyn Store>,
    pub brain: Arc<dyn Brain>,
    pub sandbox: Arc<dyn Sandbox>,
    pub githost: Arc<dyn GitHost>,
}

impl Engine {
    pub fn new(
        store: Arc<dyn Store>,
        brain: Arc<dyn Brain>,
        sandbox: Arc<dyn Sandbox>,
        githost: Arc<dyn GitHost>,
    ) -> Self {
        tracing::debug!("initialized durable execution engine");
        Self {
            store,
            brain,
            sandbox,
            githost,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn failpoint_macro_compiles_and_is_inert_when_unset() {
        failpoint!("after_claim");
        failpoint!("after_decide");
        failpoint!("after_step_planned");
        failpoint!("after_step_started");
        failpoint!("after_execute");
        failpoint!("after_checkpoint");
        failpoint!("after_push");
        failpoint!("after_pr_create");
        failpoint!("while_waiting_approval");
    }
}
