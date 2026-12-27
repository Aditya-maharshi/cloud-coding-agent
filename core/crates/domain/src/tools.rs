use std::path::{Component, Path};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::types::ReplayClass;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PathValidationError {
    #[error("path must not be empty")]
    Empty,
    #[error("path must not contain null bytes")]
    NullByte,
    #[error("path must be relative, not absolute: {0}")]
    Absolute(String),
    #[error("path must not contain parent directory traversal ('..'): {0}")]
    ParentTraversal(String),
}

/// Validates that a tool path is strictly relative to the workspace and does not
/// attempt to escape via absolute paths, drive prefixes, or `..` traversal.
pub fn validate_relative_path(path: &str) -> Result<(), PathValidationError> {
    if path.is_empty() {
        return Err(PathValidationError::Empty);
    }
    if path.contains('\0') {
        return Err(PathValidationError::NullByte);
    }
    if path.starts_with('/') || path.starts_with('\\') {
        return Err(PathValidationError::Absolute(path.to_string()));
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(PathValidationError::Absolute(path.to_string()));
    }

    for segment in path.split(['/', '\\']) {
        if segment == ".." {
            return Err(PathValidationError::ParentTraversal(path.to_string()));
        }
    }

    for component in Path::new(path).components() {
        match component {
            Component::Prefix(_) | Component::RootDir => {
                return Err(PathValidationError::Absolute(path.to_string()));
            }
            Component::ParentDir => {
                return Err(PathValidationError::ParentTraversal(path.to_string()));
            }
            Component::CurDir | Component::Normal(_) => {}
        }
    }

    Ok(())
}

/// Computes a deterministic lowercase hex SHA-256 hash over canonical JSON
/// (compact encoding with recursively sorted object keys).
pub fn compute_args_hash(args: &serde_json::Value) -> String {
    let mut canonical = String::new();
    write_canonical_json(args, &mut canonical);

    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    let digest = hasher.finalize();

    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

fn write_canonical_json(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::Null => out.push_str("null"),
        serde_json::Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        serde_json::Value::Number(n) => out.push_str(&n.to_string()),
        serde_json::Value::String(s) => {
            if let Ok(encoded) = serde_json::to_string(s) {
                out.push_str(&encoded);
            }
        }
        serde_json::Value::Array(items) => {
            out.push('[');
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                write_canonical_json(item, out);
            }
            out.push(']');
        }
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (idx, key) in keys.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                if let Ok(encoded_key) = serde_json::to_string(key) {
                    out.push_str(&encoded_key);
                }
                out.push(':');
                if let Some(val) = map.get(*key) {
                    write_canonical_json(val, out);
                }
            }
            out.push('}');
        }
    }
}

#[derive(Debug, Error)]
pub enum ToolParseError {
    #[error("unknown tool: {0}")]
    UnknownTool(String),
    #[error("invalid arguments for tool '{tool}': {source}")]
    InvalidArgs {
        tool: String,
        #[source]
        source: serde_json::Error,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tool", content = "args", rename_all = "snake_case")]
pub enum ToolCall {
    SetPlan {
        items: Vec<String>,
    },
    ListFiles {
        path: String,
    },
    Search {
        pattern: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
    },
    ReadFile {
        path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_line: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end_line: Option<u32>,
    },
    WriteFile {
        path: String,
        content: String,
    },
    EditFile {
        path: String,
        old: String,
        new: String,
    },
    DeleteFile {
        path: String,
    },
    RunCommand {
        command: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        timeout_s: Option<u32>,
        #[serde(default)]
        network: bool,
    },
    Finish {
        commit_message: String,
        pr_title: String,
        pr_body: String,
    },
    Publish {
        branch: String,
        title: String,
    },
}

impl ToolCall {
    pub fn tool_name(&self) -> &'static str {
        match self {
            Self::SetPlan { .. } => "set_plan",
            Self::ListFiles { .. } => "list_files",
            Self::Search { .. } => "search",
            Self::ReadFile { .. } => "read_file",
            Self::WriteFile { .. } => "write_file",
            Self::EditFile { .. } => "edit_file",
            Self::DeleteFile { .. } => "delete_file",
            Self::RunCommand { .. } => "run_command",
            Self::Finish { .. } => "finish",
            Self::Publish { .. } => "publish",
        }
    }

    pub fn replay_class(&self) -> ReplayClass {
        match self {
            Self::SetPlan { .. }
            | Self::ListFiles { .. }
            | Self::Search { .. }
            | Self::ReadFile { .. }
            | Self::Finish { .. } => ReplayClass::Pure,
            Self::WriteFile { .. }
            | Self::EditFile { .. }
            | Self::DeleteFile { .. }
            | Self::RunCommand { .. } => ReplayClass::Workspace,
            Self::Publish { .. } => ReplayClass::External,
        }
    }

    /// Returns whether executing this tool requires human approval.
    /// `is_tracked` is consulted for `delete_file` (required if the file is tracked in git).
    pub fn requires_approval(&self, is_tracked: bool) -> bool {
        match self {
            Self::DeleteFile { .. } => is_tracked,
            Self::RunCommand { network, .. } => *network,
            Self::Publish { .. } => true,
            Self::SetPlan { .. }
            | Self::ListFiles { .. }
            | Self::Search { .. }
            | Self::ReadFile { .. }
            | Self::WriteFile { .. }
            | Self::EditFile { .. }
            | Self::Finish { .. } => false,
        }
    }

    pub fn from_name_and_args(tool: &str, args: serde_json::Value) -> Result<Self, ToolParseError> {
        let known = matches!(
            tool,
            "set_plan"
                | "list_files"
                | "search"
                | "read_file"
                | "write_file"
                | "edit_file"
                | "delete_file"
                | "run_command"
                | "finish"
                | "publish"
        );
        if !known {
            return Err(ToolParseError::UnknownTool(tool.to_string()));
        }
        let tagged = serde_json::json!({
            "tool": tool,
            "args": args,
        });
        serde_json::from_value(tagged).map_err(|source| ToolParseError::InvalidArgs {
            tool: tool.to_string(),
            source,
        })
    }

    pub fn to_args_value(&self) -> Result<serde_json::Value, serde_json::Error> {
        let tagged = serde_json::to_value(self)?;
        Ok(tagged
            .get("args")
            .cloned()
            .unwrap_or(serde_json::Value::Null))
    }

    pub fn validate_paths(&self) -> Result<(), PathValidationError> {
        match self {
            Self::ListFiles { path }
            | Self::ReadFile { path, .. }
            | Self::WriteFile { path, .. }
            | Self::EditFile { path, .. }
            | Self::DeleteFile { path } => validate_relative_path(path),
            Self::Search { path: Some(p), .. } => validate_relative_path(p),
            Self::Search { path: None, .. }
            | Self::SetPlan { .. }
            | Self::RunCommand { .. }
            | Self::Finish { .. }
            | Self::Publish { .. } => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validate_relative_path_accepts_safe_paths() {
        for path in [
            ".",
            "README.md",
            "src/lib.rs",
            "a/b/c.txt",
            "./src/main.rs",
            "foo..bar/baz.rs",
        ] {
            assert!(
                validate_relative_path(path).is_ok(),
                "expected valid path: {path}"
            );
        }
    }

    #[test]
    fn validate_relative_path_rejects_unsafe_paths() {
        assert_eq!(validate_relative_path(""), Err(PathValidationError::Empty));
        assert_eq!(
            validate_relative_path("foo\0bar"),
            Err(PathValidationError::NullByte)
        );
        for abs in ["/etc/passwd", "\\windows\\system32", "C:\\foo\\bar", "c:/a"] {
            assert!(
                matches!(
                    validate_relative_path(abs),
                    Err(PathValidationError::Absolute(_))
                ),
                "expected Absolute error for {abs}"
            );
        }
        for traversal in [
            "..",
            "../secret",
            "a/../../etc/passwd",
            "a\\..\\b",
            "foo/..",
        ] {
            assert!(
                matches!(
                    validate_relative_path(traversal),
                    Err(PathValidationError::ParentTraversal(_))
                ),
                "expected ParentTraversal error for {traversal}"
            );
        }
    }

    #[test]
    fn compute_args_hash_is_deterministic_across_key_order() {
        let a = json!({
            "b": 2,
            "a": { "z": true, "y": [1, 2, 3] },
            "c": "hello"
        });
        let b = json!({
            "c": "hello",
            "a": { "y": [1, 2, 3], "z": true },
            "b": 2
        });
        let c = json!({
            "c": "hello",
            "a": { "y": [1, 3, 2], "z": true },
            "b": 2
        });

        let hash_a = compute_args_hash(&a);
        let hash_b = compute_args_hash(&b);
        let hash_c = compute_args_hash(&c);

        assert_eq!(hash_a.len(), 64);
        assert_eq!(hash_a, hash_b);
        assert_ne!(hash_a, hash_c);
    }

    #[test]
    fn tool_call_metadata_and_roundtrips() {
        let cases = vec![
            (
                ToolCall::SetPlan {
                    items: vec!["step 1".to_string()],
                },
                "set_plan",
                ReplayClass::Pure,
                false,
                false,
            ),
            (
                ToolCall::ListFiles {
                    path: ".".to_string(),
                },
                "list_files",
                ReplayClass::Pure,
                false,
                false,
            ),
            (
                ToolCall::Search {
                    pattern: "fn main".to_string(),
                    path: Some("src".to_string()),
                },
                "search",
                ReplayClass::Pure,
                false,
                false,
            ),
            (
                ToolCall::ReadFile {
                    path: "src/lib.rs".to_string(),
                    start_line: Some(1),
                    end_line: Some(20),
                },
                "read_file",
                ReplayClass::Pure,
                false,
                false,
            ),
            (
                ToolCall::WriteFile {
                    path: "src/new.rs".to_string(),
                    content: "pub fn hi() {}".to_string(),
                },
                "write_file",
                ReplayClass::Workspace,
                false,
                false,
            ),
            (
                ToolCall::EditFile {
                    path: "src/lib.rs".to_string(),
                    old: "foo".to_string(),
                    new: "bar".to_string(),
                },
                "edit_file",
                ReplayClass::Workspace,
                false,
                false,
            ),
            (
                ToolCall::DeleteFile {
                    path: "old.txt".to_string(),
                },
                "delete_file",
                ReplayClass::Workspace,
                false,
                true,
            ),
            (
                ToolCall::RunCommand {
                    command: "pytest".to_string(),
                    timeout_s: Some(60),
                    network: false,
                },
                "run_command",
                ReplayClass::Workspace,
                false,
                false,
            ),
            (
                ToolCall::RunCommand {
                    command: "curl https://example.com".to_string(),
                    timeout_s: Some(30),
                    network: true,
                },
                "run_command",
                ReplayClass::Workspace,
                true,
                true,
            ),
            (
                ToolCall::Finish {
                    commit_message: "fix bug".to_string(),
                    pr_title: "Fix bug".to_string(),
                    pr_body: "Details".to_string(),
                },
                "finish",
                ReplayClass::Pure,
                false,
                false,
            ),
            (
                ToolCall::Publish {
                    branch: "agent/123".to_string(),
                    title: "Fix bug".to_string(),
                },
                "publish",
                ReplayClass::External,
                true,
                true,
            ),
        ];

        for (call, name, replay_class, approval_untracked, approval_tracked) in cases {
            assert_eq!(call.tool_name(), name);
            assert_eq!(call.replay_class(), replay_class);
            assert_eq!(call.requires_approval(false), approval_untracked);
            assert_eq!(call.requires_approval(true), approval_tracked);
            assert!(call.validate_paths().is_ok());

            let args = call.to_args_value().unwrap();
            let parsed = ToolCall::from_name_and_args(name, args).unwrap();
            assert_eq!(parsed, call);

            let serialized = serde_json::to_string(&call).unwrap();
            let deserialized: ToolCall = serde_json::from_str(&serialized).unwrap();
            assert_eq!(deserialized, call);
        }

        assert!(matches!(
            ToolCall::from_name_and_args("nonexistent", json!({})),
            Err(ToolParseError::UnknownTool(_))
        ));
    }
}
