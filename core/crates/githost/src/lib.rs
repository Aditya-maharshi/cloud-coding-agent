use thiserror::Error;

pub use domain::{GitHost, GitHostError, PullRequest};

#[derive(Debug, Error)]
pub enum GitHubHostError {
    #[error("githost not implemented yet")]
    Unimplemented,
}

/// GitHub-backed implementation of [`domain::GitHost`] (implemented in M5).
#[derive(Debug, Default)]
pub struct GitHubHost;
