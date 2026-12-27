use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::tools::{PathValidationError, ToolCall};
use crate::types::{
    Approval, Event, EventPayload, GitSha, OutputStream, ReplayClass, Run, RunStatus, Step,
    StepStatus,
};

// ---------------------------------------------------------------------------
// Brain
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecideRequest {
    pub run_id: Uuid,
    pub step_no: i32,
    pub task: String,
    pub test_command: Option<String>,
    pub history: Vec<HistoryEntry>,
    pub budget: Budget,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub step_no: i32,
    pub tool: String,
    pub args: serde_json::Value,
    pub ok: bool,
    pub output: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub steps_left: i32,
    pub tokens_left: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub thought: String,
    pub tool: String,
    pub args: serde_json::Value,
    pub usage: TokenUsage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input_tokens: i64,
    pub output_tokens: i64,
}

impl TokenUsage {
    pub fn total(&self) -> i64 {
        self.input_tokens.saturating_add(self.output_tokens)
    }
}

#[derive(Debug, Error)]
pub enum BrainError {
    /// HTTP 422: model produced invalid output; worker retries up to 3 times.
    #[error("invalid model output: {0}")]
    InvalidModelOutput(String),
    /// HTTP 429: rate limited; worker retries with backoff.
    #[error("brain rate limited: {message}")]
    RateLimited {
        retry_after_ms: Option<u64>,
        message: String,
    },
    /// HTTP 503: upstream unavailable; worker retries with backoff.
    #[error("brain unavailable: {message}")]
    Unavailable {
        retry_after_ms: Option<u64>,
        message: String,
    },
    /// HTTP 401: bad shared secret or auth failure; fatal.
    #[error("brain unauthorized: {0}")]
    Unauthorized(String),
    /// Network, timeout, or unexpected HTTP transport failure.
    #[error("brain transport error: {0}")]
    Transport(String),
}

#[async_trait]
pub trait Brain: Send + Sync {
    async fn decide(&self, req: DecideRequest) -> Result<Decision, BrainError>;
}

// ---------------------------------------------------------------------------
// Sandbox
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    pub run_id: Uuid,
    pub epoch: i64,
    pub path: PathBuf,
    pub container_id: Option<String>,
    pub base_sha: GitSha,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolResult {
    pub ok: bool,
    pub output: String,
    pub summary: String,
    pub exit_code: Option<i32>,
    pub truncated: bool,
}

#[derive(Debug, Error)]
pub enum SandboxError {
    #[error("invalid path: {0}")]
    InvalidPath(#[from] PathValidationError),
    #[error("command timed out after {timeout_s}s")]
    Timeout { timeout_s: u32 },
    #[error("execution failed: {0}")]
    ExecutionFailed(String),
    #[error("checkpoint failed: {0}")]
    CheckpointFailed(String),
    #[error("container error: {0}")]
    Container(String),
    #[error("sandbox I/O error: {0}")]
    Io(String),
}

#[async_trait]
pub trait OutputSink: Send + Sync {
    async fn write(&self, stream: OutputStream, chunk: &str) -> Result<(), SandboxError>;
}

#[async_trait]
pub trait Sandbox: Send + Sync {
    async fn prepare(
        &self,
        run: &Run,
        epoch: i64,
        checkpoint: Option<&GitSha>,
    ) -> Result<Workspace, SandboxError>;

    async fn execute(
        &self,
        ws: &Workspace,
        call: &ToolCall,
        output_sink: Arc<dyn OutputSink>,
    ) -> Result<ToolResult, SandboxError>;

    async fn checkpoint(&self, ws: &Workspace, step_no: i32) -> Result<GitSha, SandboxError>;

    async fn destroy(&self, run_id: Uuid) -> Result<(), SandboxError>;
}

// ---------------------------------------------------------------------------
// GitHost
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequest {
    pub number: u64,
    pub url: String,
    pub branch: String,
    pub title: String,
}

#[derive(Debug, Error)]
pub enum GitHostError {
    #[error("git host unauthorized: {0}")]
    Unauthorized(String),
    #[error("git host resource not found: {0}")]
    NotFound(String),
    #[error("git host rate limited: {message}")]
    RateLimited {
        retry_after_ms: Option<u64>,
        message: String,
    },
    #[error("git host conflict: {0}")]
    Conflict(String),
    #[error("git command failed: {0}")]
    GitFailed(String),
    #[error("git host transport error: {0}")]
    Transport(String),
}

#[async_trait]
pub trait GitHost: Send + Sync {
    async fn remote_sha(
        &self,
        repo_url: &str,
        branch: &str,
    ) -> Result<Option<GitSha>, GitHostError>;

    async fn push(&self, run: &Run, sha: &GitSha, branch: &str) -> Result<(), GitHostError>;

    async fn find_pr(
        &self,
        repo_url: &str,
        branch: &str,
    ) -> Result<Option<PullRequest>, GitHostError>;

    async fn open_pr(
        &self,
        repo_url: &str,
        base_branch: &str,
        branch: &str,
        title: &str,
        body: &str,
    ) -> Result<PullRequest, GitHostError>;
}

// ---------------------------------------------------------------------------
// Store
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewStep {
    pub step_no: i32,
    pub thought: String,
    pub tool: String,
    pub args: serde_json::Value,
    pub args_hash: String,
    pub replay_class: ReplayClass,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepOutcome {
    pub status: StepStatus,
    pub result: serde_json::Value,
    pub summary: String,
    pub ok: bool,
    pub checkpoint_sha: Option<GitSha>,
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("lease lost for run {run_id} at epoch {lease_epoch}")]
    LeaseLost { run_id: Uuid, lease_epoch: i64 },
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("invalid state transition: {0}")]
    InvalidState(String),
    #[error("database error: {0}")]
    Database(String),
}

#[async_trait]
pub trait Store: Send + Sync {
    async fn claim_next_run(
        &self,
        worker_id: &str,
        lease_duration_secs: i64,
    ) -> Result<Option<Run>, StoreError>;

    async fn heartbeat(
        &self,
        run_id: Uuid,
        lease_epoch: i64,
        lease_duration_secs: i64,
    ) -> Result<(), StoreError>;

    async fn plan_step(
        &self,
        run_id: Uuid,
        lease_epoch: i64,
        step: NewStep,
        tokens_delta: i64,
    ) -> Result<Step, StoreError>;

    async fn start_step(
        &self,
        run_id: Uuid,
        lease_epoch: i64,
        step_no: i32,
    ) -> Result<Step, StoreError>;

    async fn finish_step(
        &self,
        run_id: Uuid,
        lease_epoch: i64,
        step_no: i32,
        outcome: StepOutcome,
    ) -> Result<Step, StoreError>;

    async fn set_status(
        &self,
        run_id: Uuid,
        lease_epoch: i64,
        status: RunStatus,
        reason: Option<&str>,
        pr_url: Option<&str>,
        release_lease: bool,
    ) -> Result<(), StoreError>;

    async fn request_approval(
        &self,
        run_id: Uuid,
        lease_epoch: i64,
        step_no: i32,
        args_hash: &str,
    ) -> Result<Approval, StoreError>;

    async fn append_event(
        &self,
        run_id: Uuid,
        lease_epoch: i64,
        payload: EventPayload,
    ) -> Result<Event, StoreError>;

    // Recovery read/write helpers
    async fn get_run(&self, run_id: Uuid) -> Result<Option<Run>, StoreError>;

    async fn list_steps(&self, run_id: Uuid) -> Result<Vec<Step>, StoreError>;

    async fn get_approval(
        &self,
        run_id: Uuid,
        step_no: i32,
    ) -> Result<Option<Approval>, StoreError>;

    async fn set_base_sha(
        &self,
        run_id: Uuid,
        lease_epoch: i64,
        base_sha: &GitSha,
    ) -> Result<(), StoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn _assert_object_safe(
        _brain: Arc<dyn Brain>,
        _sandbox: Arc<dyn Sandbox>,
        _sink: Arc<dyn OutputSink>,
        _githost: Arc<dyn GitHost>,
        _store: Arc<dyn Store>,
    ) {
    }

    #[test]
    fn traits_are_object_safe_and_send_sync() {
        fn assert_send_sync<T: Send + Sync + ?Sized>() {}

        assert_send_sync::<dyn Brain>();
        assert_send_sync::<dyn Sandbox>();
        assert_send_sync::<dyn OutputSink>();
        assert_send_sync::<dyn GitHost>();
        assert_send_sync::<dyn Store>();

        let _ = _assert_object_safe;
    }

    #[test]
    fn decide_request_and_decision_serde_roundtrip() {
        let req = DecideRequest {
            run_id: Uuid::new_v4(),
            step_no: 1,
            task: "Fix tests".to_string(),
            test_command: Some("pytest".to_string()),
            history: vec![HistoryEntry {
                step_no: 0,
                tool: "list_files".to_string(),
                args: serde_json::json!({"path": "."}),
                ok: true,
                output: "README.md\n".to_string(),
            }],
            budget: Budget {
                steps_left: 59,
                tokens_left: 499_000,
            },
        };
        let encoded = serde_json::to_string(&req).unwrap();
        let decoded: DecideRequest = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, req);

        let decision = Decision {
            thought: "Read the failing test".to_string(),
            tool: "read_file".to_string(),
            args: serde_json::json!({"path": "tests/test_app.py"}),
            usage: TokenUsage {
                input_tokens: 120,
                output_tokens: 45,
            },
        };
        assert_eq!(decision.usage.total(), 165);
        let encoded = serde_json::to_string(&decision).unwrap();
        let decoded: Decision = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, decision);
    }
}
