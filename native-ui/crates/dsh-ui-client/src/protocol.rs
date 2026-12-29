//! Wire types for the DeepSeek Harness SDK runtime protocol.
//!
//! These mirror `packages/sdk/protocol/src/types.ts`. Only the fields a native
//! frontend needs are typed; unknown payload fields stay in the raw
//! [`serde_json::Value`] the session event carried.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Runtime identity returned by `initialize`.
#[derive(Debug, Clone, Deserialize)]
pub struct ServerInfo {
    /// Wire-stable runtime name (`deepseek-harness-sdk-runtime`).
    pub name: String,
    /// Runtime version.
    pub version: String,
}

/// Result of the process-wide `initialize` handshake.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    /// Identity of the runtime that answered.
    pub server_info: ServerInfo,
}

/// Parameters of the process-wide `initialize` handshake.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeParams {
    /// Working directory recorded on every session the runtime creates.
    pub cwd: String,
    /// Provider route every created agent runs on.
    pub provider: String,
    /// Model every created agent runs on.
    pub model: String,
    /// Optional adapter-owned reasoning effort.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Optional positive output-token cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    /// Ask the runtime to route permission requests to this client.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_requests: Option<bool>,
}

impl InitializeParams {
    /// Build handshake parameters with every optional field unset.
    pub fn new(
        cwd: impl Into<String>,
        provider: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            cwd: cwd.into(),
            provider: provider.into(),
            model: model.into(),
            reasoning_effort: None,
            max_tokens: None,
            approval_requests: Some(true),
        }
    }
}

/// One text content block of a prompt or model message.
pub fn text_block(text: &str) -> Value {
    serde_json::json!({ "type": "text", "text": text })
}

/// A server-to-client JSON-RPC notification.
#[derive(Debug, Clone)]
pub struct Notification {
    /// JSON-RPC method name, for example `session.event`.
    pub method: String,
    /// Method parameters.
    pub params: Value,
}

/// A server-to-client JSON-RPC request that needs an answer from this client.
#[derive(Debug, Clone)]
pub struct ServerRequest {
    /// JSON-RPC request id, echoed in the response.
    pub id: Value,
    /// Request method, for example `approval/request`.
    pub method: String,
    /// Request parameters.
    pub params: Value,
}

/// Everything the runtime sends that is not a response to one of our calls.
#[derive(Debug, Clone)]
pub enum ServerMessage {
    /// A notification.
    Notification(Notification),
    /// A request this client must answer.
    Request(ServerRequest),
    /// A line that was not valid JSON-RPC; the transport keeps running.
    Malformed(String),
    /// The runtime's stdout closed.
    Closed,
}
