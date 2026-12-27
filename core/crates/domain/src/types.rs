use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("invalid {kind} value: {value}")]
pub struct EnumParseError {
    pub kind: &'static str,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Queued,
    Running,
    WaitingApproval,
    Paused,
    Succeeded,
    Failed,
    Cancelled,
}

impl RunStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::WaitingApproval => "waiting_approval",
            Self::Paused => "paused",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }
}

impl fmt::Display for RunStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RunStatus {
    type Err = EnumParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "waiting_approval" => Ok(Self::WaitingApproval),
            "paused" => Ok(Self::Paused),
            "succeeded" => Ok(Self::Succeeded),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            other => Err(EnumParseError {
                kind: "RunStatus",
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayClass {
    Pure,
    Workspace,
    External,
}

impl ReplayClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pure => "pure",
            Self::Workspace => "workspace",
            Self::External => "external",
        }
    }
}

impl fmt::Display for ReplayClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ReplayClass {
    type Err = EnumParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pure" => Ok(Self::Pure),
            "workspace" => Ok(Self::Workspace),
            "external" => Ok(Self::External),
            other => Err(EnumParseError {
                kind: "ReplayClass",
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Planned,
    AwaitingApproval,
    Started,
    Succeeded,
    Failed,
    Rejected,
}

impl StepStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::AwaitingApproval => "awaiting_approval",
            Self::Started => "started",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Rejected => "rejected",
        }
    }
}

impl fmt::Display for StepStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for StepStatus {
    type Err = EnumParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "planned" => Ok(Self::Planned),
            "awaiting_approval" => Ok(Self::AwaitingApproval),
            "started" => Ok(Self::Started),
            "succeeded" => Ok(Self::Succeeded),
            "failed" => Ok(Self::Failed),
            "rejected" => Ok(Self::Rejected),
            other => Err(EnumParseError {
                kind: "StepStatus",
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
}

impl ApprovalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }
}

impl fmt::Display for ApprovalStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ApprovalStatus {
    type Err = EnumParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "rejected" => Ok(Self::Rejected),
            other => Err(EnumParseError {
                kind: "ApprovalStatus",
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approve,
    Reject,
}

impl ApprovalDecision {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::Reject => "reject",
        }
    }
}

impl fmt::Display for ApprovalDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ApprovalDecision {
    type Err = EnumParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "approve" => Ok(Self::Approve),
            "reject" => Ok(Self::Reject),
            other => Err(EnumParseError {
                kind: "ApprovalDecision",
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputStream {
    Stdout,
    Stderr,
}

impl OutputStream {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
        }
    }
}

impl fmt::Display for OutputStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for OutputStream {
    type Err = EnumParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "stdout" => Ok(Self::Stdout),
            "stderr" => Ok(Self::Stderr),
            other => Err(EnumParseError {
                kind: "OutputStream",
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GitSha(pub String);

impl GitSha {
    pub fn new(sha: impl Into<String>) -> Self {
        Self(sha.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GitSha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for GitSha {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl AsRef<str> for GitSha {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub id: Uuid,
    pub idempotency_key: String,
    pub request_hash: String,
    pub repo_url: String,
    pub base_branch: String,
    pub base_sha: Option<GitSha>,
    pub task: String,
    pub setup_command: Option<String>,
    pub test_command: Option<String>,
    pub status: RunStatus,
    pub pause_requested: bool,
    pub lease_owner: Option<String>,
    pub lease_epoch: i64,
    pub lease_expires_at: Option<DateTime<Utc>>,
    pub last_seq: i64,
    pub max_steps: i32,
    pub max_tokens: i64,
    pub tokens_used: i64,
    pub pr_url: Option<String>,
    pub error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub run_id: Uuid,
    pub step_no: i32,
    pub thought: String,
    pub tool: String,
    pub args: serde_json::Value,
    pub args_hash: String,
    pub replay_class: ReplayClass,
    pub status: StepStatus,
    pub attempts: i32,
    pub result: Option<serde_json::Value>,
    pub checkpoint_sha: Option<GitSha>,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    pub id: Uuid,
    pub run_id: Uuid,
    pub step_no: i32,
    pub args_hash: String,
    pub status: ApprovalStatus,
    pub comment: Option<String>,
    pub decided_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub run_id: Uuid,
    pub seq: i64,
    #[serde(rename = "type")]
    pub event_type: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum EventPayload {
    #[serde(rename = "run.status")]
    RunStatus {
        status: RunStatus,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    #[serde(rename = "step.planned")]
    StepPlanned {
        step_no: i32,
        tool: String,
        args: serde_json::Value,
        thought: String,
    },
    #[serde(rename = "step.started")]
    StepStarted { step_no: i32, attempt: i32 },
    #[serde(rename = "step.output")]
    StepOutput {
        step_no: i32,
        stream: OutputStream,
        chunk: String,
    },
    #[serde(rename = "step.finished")]
    StepFinished {
        step_no: i32,
        ok: bool,
        summary: String,
    },
    #[serde(rename = "approval.requested")]
    ApprovalRequested { approval_id: Uuid, step_no: i32 },
    #[serde(rename = "approval.decided")]
    ApprovalDecided {
        approval_id: Uuid,
        step_no: i32,
        decision: ApprovalDecision,
    },
    #[serde(rename = "run.recovered")]
    RunRecovered { epoch: i64, from_step: i32 },
    #[serde(rename = "pr.opened")]
    PrOpened { url: String },
}

impl EventPayload {
    pub fn event_type(&self) -> &'static str {
        match self {
            Self::RunStatus { .. } => "run.status",
            Self::StepPlanned { .. } => "step.planned",
            Self::StepStarted { .. } => "step.started",
            Self::StepOutput { .. } => "step.output",
            Self::StepFinished { .. } => "step.finished",
            Self::ApprovalRequested { .. } => "approval.requested",
            Self::ApprovalDecided { .. } => "approval.decided",
            Self::RunRecovered { .. } => "run.recovered",
            Self::PrOpened { .. } => "pr.opened",
        }
    }

    pub fn payload_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        let tagged = serde_json::to_value(self)?;
        Ok(tagged
            .get("payload")
            .cloned()
            .unwrap_or(serde_json::Value::Null))
    }

    pub fn from_type_and_payload(
        event_type: &str,
        payload: serde_json::Value,
    ) -> Result<Self, serde_json::Error> {
        let tagged = serde_json::json!({
            "type": event_type,
            "payload": payload,
        });
        serde_json::from_value(tagged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn enum_serde_and_str_roundtrips() {
        let statuses = [
            (RunStatus::Queued, "queued", false),
            (RunStatus::Running, "running", false),
            (RunStatus::WaitingApproval, "waiting_approval", false),
            (RunStatus::Paused, "paused", false),
            (RunStatus::Succeeded, "succeeded", true),
            (RunStatus::Failed, "failed", true),
            (RunStatus::Cancelled, "cancelled", true),
        ];
        for (status, expected, terminal) in statuses {
            assert_eq!(status.as_str(), expected);
            assert_eq!(status.is_terminal(), terminal);
            assert_eq!(RunStatus::from_str(expected).unwrap(), status);
            let encoded = serde_json::to_string(&status).unwrap();
            assert_eq!(encoded, format!("\"{expected}\""));
            let decoded: RunStatus = serde_json::from_str(&encoded).unwrap();
            assert_eq!(decoded, status);
        }

        for (rc, expected) in [
            (ReplayClass::Pure, "pure"),
            (ReplayClass::Workspace, "workspace"),
            (ReplayClass::External, "external"),
        ] {
            assert_eq!(rc.as_str(), expected);
            assert_eq!(ReplayClass::from_str(expected).unwrap(), rc);
            let decoded: ReplayClass =
                serde_json::from_str(&serde_json::to_string(&rc).unwrap()).unwrap();
            assert_eq!(decoded, rc);
        }

        for (st, expected) in [
            (StepStatus::Planned, "planned"),
            (StepStatus::AwaitingApproval, "awaiting_approval"),
            (StepStatus::Started, "started"),
            (StepStatus::Succeeded, "succeeded"),
            (StepStatus::Failed, "failed"),
            (StepStatus::Rejected, "rejected"),
        ] {
            assert_eq!(st.as_str(), expected);
            assert_eq!(StepStatus::from_str(expected).unwrap(), st);
            let decoded: StepStatus =
                serde_json::from_str(&serde_json::to_string(&st).unwrap()).unwrap();
            assert_eq!(decoded, st);
        }

        for (ap, expected) in [
            (ApprovalStatus::Pending, "pending"),
            (ApprovalStatus::Approved, "approved"),
            (ApprovalStatus::Rejected, "rejected"),
        ] {
            assert_eq!(ap.as_str(), expected);
            assert_eq!(ApprovalStatus::from_str(expected).unwrap(), ap);
            let decoded: ApprovalStatus =
                serde_json::from_str(&serde_json::to_string(&ap).unwrap()).unwrap();
            assert_eq!(decoded, ap);
        }

        for (dec, expected) in [
            (ApprovalDecision::Approve, "approve"),
            (ApprovalDecision::Reject, "reject"),
        ] {
            assert_eq!(dec.as_str(), expected);
            assert_eq!(ApprovalDecision::from_str(expected).unwrap(), dec);
            let decoded: ApprovalDecision =
                serde_json::from_str(&serde_json::to_string(&dec).unwrap()).unwrap();
            assert_eq!(decoded, dec);
        }

        for (stream, expected) in [
            (OutputStream::Stdout, "stdout"),
            (OutputStream::Stderr, "stderr"),
        ] {
            assert_eq!(stream.as_str(), expected);
            assert_eq!(OutputStream::from_str(expected).unwrap(), stream);
            let decoded: OutputStream =
                serde_json::from_str(&serde_json::to_string(&stream).unwrap()).unwrap();
            assert_eq!(decoded, stream);
        }
    }

    #[test]
    fn event_payload_all_nine_variants_roundtrip() {
        let approval_id = Uuid::new_v4();
        let events = vec![
            (
                "run.status",
                EventPayload::RunStatus {
                    status: RunStatus::Running,
                    reason: Some("claimed".to_string()),
                },
            ),
            (
                "step.planned",
                EventPayload::StepPlanned {
                    step_no: 1,
                    tool: "read_file".to_string(),
                    args: json!({"path": "README.md"}),
                    thought: "inspect readme".to_string(),
                },
            ),
            (
                "step.started",
                EventPayload::StepStarted {
                    step_no: 1,
                    attempt: 1,
                },
            ),
            (
                "step.output",
                EventPayload::StepOutput {
                    step_no: 1,
                    stream: OutputStream::Stdout,
                    chunk: "ok\n".to_string(),
                },
            ),
            (
                "step.finished",
                EventPayload::StepFinished {
                    step_no: 1,
                    ok: true,
                    summary: "read 10 lines".to_string(),
                },
            ),
            (
                "approval.requested",
                EventPayload::ApprovalRequested {
                    approval_id,
                    step_no: 2,
                },
            ),
            (
                "approval.decided",
                EventPayload::ApprovalDecided {
                    approval_id,
                    step_no: 2,
                    decision: ApprovalDecision::Approve,
                },
            ),
            (
                "run.recovered",
                EventPayload::RunRecovered {
                    epoch: 3,
                    from_step: 2,
                },
            ),
            (
                "pr.opened",
                EventPayload::PrOpened {
                    url: "https://github.com/org/repo/pull/1".to_string(),
                },
            ),
        ];

        for (expected_type, payload) in events {
            assert_eq!(payload.event_type(), expected_type);
            let inner = payload.payload_json().unwrap();
            let reconstructed = EventPayload::from_type_and_payload(expected_type, inner).unwrap();
            assert_eq!(reconstructed, payload);

            let serialized = serde_json::to_string(&payload).unwrap();
            let deserialized: EventPayload = serde_json::from_str(&serialized).unwrap();
            assert_eq!(deserialized, payload);
        }
    }

    #[test]
    fn git_sha_serde_transparent() {
        let sha = GitSha::new("abcdef1234567890");
        let encoded = serde_json::to_string(&sha).unwrap();
        assert_eq!(encoded, "\"abcdef1234567890\"");
        let decoded: GitSha = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, sha);
    }
}
