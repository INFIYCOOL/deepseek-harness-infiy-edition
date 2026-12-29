//! Native frontend client for the DeepSeek Harness SDK runtime.
//!
//! A frontend spawns `dsh --profile sdk`, completes the `initialize` handshake,
//! then submits prompts and renders the [`UiEvent`] stream produced from the
//! runtime's session notifications. The transport and event model are shared by
//! the GTK4 and terminal frontends so both speak one protocol and one set of
//! rendering rules.

mod event;
mod options;
mod protocol;
mod transport;

pub use event::{to_ui_event, UiEvent};
pub use options::{parse, Options, ParseOutcome, RUNTIME_USAGE};
pub use protocol::{
    text_block, InitializeParams, InitializeResult, Notification, ServerInfo, ServerMessage,
    ServerRequest,
};
pub use transport::{ClientError, Connection, LaunchConfig};

use std::sync::mpsc;
use std::time::Duration;

use serde_json::{json, Value};

/// Bound on the `initialize` handshake, matching the SDK's own default.
pub const INITIALIZE_TIMEOUT: Duration = Duration::from_secs(30);
/// Bound on ordinary request responses.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(60);

/// Receipt for one submitted prompt or native command.
#[derive(Debug, Clone, PartialEq)]
pub enum QueryAccepted {
    /// The prompt was queued as a user message.
    Prompt {
        /// Identity of the queued user message.
        message_id: String,
    },
    /// A native command ran and settled.
    Command {
        /// Raw command execution record.
        execution: Value,
    },
}

/// A connected runtime and its `initialize` result.
pub struct HarnessClient {
    connection: Connection,
    runtime: InitializeResult,
}

impl HarnessClient {
    /// Spawn the runtime, complete the handshake, and return the client with
    /// the receiver of translated frontend events.
    ///
    /// The event receiver ends when the runtime's stdout closes.
    pub fn connect<F>(
        config: LaunchConfig,
        params: InitializeParams,
        on_stderr: F,
    ) -> Result<(Self, mpsc::Receiver<UiEvent>), ClientError>
    where
        F: FnMut(&str) + Send + 'static,
    {
        let mut connection = Connection::spawn(&config, on_stderr)?;
        let wire_events = connection.take_events();
        let (ui_tx, ui_rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("dsh-ui-events".into())
            .spawn(move || {
                for message in wire_events {
                    match message {
                        ServerMessage::Closed => break,
                        other => {
                            if let Some(event) = to_ui_event(&other) {
                                if ui_tx.send(event).is_err() {
                                    break;
                                }
                            }
                        }
                    }
                }
            })?;
        let result = connection.call(
            "initialize",
            serde_json::to_value(&params).map_err(|err| ClientError::Protocol(err.to_string()))?,
            INITIALIZE_TIMEOUT,
        )?;
        let runtime: InitializeResult = serde_json::from_value(result)
            .map_err(|err| ClientError::Protocol(format!("initialize result: {err}")))?;
        Ok((
            Self {
                connection,
                runtime,
            },
            ui_rx,
        ))
    }

    /// Runtime identity returned by the handshake.
    pub fn runtime(&self) -> &ServerInfo {
        &self.runtime.server_info
    }

    /// Submit ordinary input through the SDK's command-aware entry.
    pub fn query(&self, session_id: &str, prompt: &str) -> Result<QueryAccepted, ClientError> {
        let result = self.connection.call(
            "session/query",
            json!({
                "sessionId": session_id,
                "contentBlocks": [text_block(prompt)],
            }),
            CALL_TIMEOUT,
        )?;
        match result.get("kind").and_then(Value::as_str) {
            Some("command") => Ok(QueryAccepted::Command {
                execution: result.get("execution").cloned().unwrap_or(Value::Null),
            }),
            _ => Ok(QueryAccepted::Prompt {
                message_id: result
                    .get("messageId")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            }),
        }
    }

    /// Restore a persisted session without submitting new input.
    pub fn resume(&self, session_id: &str) -> Result<(), ClientError> {
        self.connection.call(
            "session/resume",
            json!({ "sessionId": session_id }),
            CALL_TIMEOUT,
        )?;
        Ok(())
    }

    /// Wait until the session and its managed descendants are idle.
    pub fn wait(&self, session_id: &str) -> Result<(), ClientError> {
        self.connection.call(
            "session/wait",
            json!({ "sessionId": session_id }),
            CALL_TIMEOUT,
        )?;
        Ok(())
    }

    /// Answer an `approval/request` with one of `allowed-once`, `rejected`, or `cancelled`.
    pub fn answer_approval(&self, id: &Value, outcome: &str) -> Result<(), ClientError> {
        self.connection.respond(id, json!({ "outcome": outcome }))
    }

    /// Decline a structured user question; answering one is not implemented yet.
    pub fn decline_question(&self, id: &Value) -> Result<(), ClientError> {
        self.connection.respond(id, json!({ "cancelled": true }))
    }

    /// Ask the runtime to exit and reap the process.
    pub fn shutdown(self) {
        self.connection.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_accepts_prompt_receipts() {
        let accepted = QueryAccepted::Prompt {
            message_id: "m1".into(),
        };
        assert!(matches!(accepted, QueryAccepted::Prompt { .. }));
    }

    #[test]
    fn handshake_params_carry_explicit_route() {
        let params = InitializeParams::new("/tmp", "deepseek-official", "deepseek-v4-flash");
        let encoded = serde_json::to_value(&params).expect("encode");
        assert_eq!(encoded["provider"], "deepseek-official");
        assert_eq!(encoded["model"], "deepseek-v4-flash");
        assert_eq!(encoded["approvalRequests"], true);
        assert!(encoded.get("reasoningEffort").is_none());
    }
}
