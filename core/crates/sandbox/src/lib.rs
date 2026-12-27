use thiserror::Error;

pub use domain::{OutputSink, Sandbox, SandboxError, ToolResult, Workspace};

#[derive(Debug, Error)]
pub enum DockerSandboxError {
    #[error("sandbox not implemented yet")]
    Unimplemented,
}

/// Docker-backed implementation of [`domain::Sandbox`] (implemented in M2).
#[derive(Debug, Default)]
pub struct DockerSandbox;
