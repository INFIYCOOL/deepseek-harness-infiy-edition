//! Translation from runtime wire frames to the frontend event model.
//!
//! Both native frontends render [`UiEvent`]; neither parses session log
//! payloads itself. Session event payload fields are read out of the raw JSON
//! the runtime sent, so a plugin's additional fields never break a frontend.

use serde_json::Value;

use crate::protocol::ServerMessage;

/// One frontend-visible fact produced by a runtime frame.
#[derive(Debug, Clone, PartialEq)]
pub enum UiEvent {
    /// A committed user-role message.
    User {
        /// Message text.
        text: String,
    },
    /// A committed assistant message.
    Assistant {
        /// Message text.
        text: String,
    },
    /// One streamed assistant text delta.
    Chunk {
        /// Delta text.
        text: String,
    },
    /// A tool call the model requested.
    ToolCall {
        /// Tool name.
        name: String,
        /// Raw JSON arguments.
        arguments: String,
    },
    /// A tool result.
    ToolResult {
        /// Result text.
        text: String,
        /// Failure reason when the tool reported an error.
        error: Option<String>,
    },
    /// The agent started or stopped running.
    Status {
        /// Whether the agent is running.
        running: bool,
    },
    /// End of one turn.
    TurnEnd {
        /// Runtime-reported end reason.
        reason: String,
    },
    /// A command query settled.
    QueryCompleted {
        /// Final assistant text.
        final_response: String,
        /// Runtime-reported outcome.
        finish_reason: String,
    },
    /// The runtime asks whether one operation may proceed.
    ApprovalRequest {
        /// Request id the answer must echo.
        id: Value,
        /// Tool whose operation needs approval.
        tool: String,
        /// Runtime-provided explanation.
        reason: Option<String>,
    },
    /// The runtime asks a structured user question.
    Question {
        /// Request id the answer must echo; answering is not implemented yet.
        id: Value,
        /// Rendered question text.
        text: String,
    },
    /// An informational record worth showing, such as a session title.
    Notice {
        /// Notice text.
        text: String,
    },
}

/// Map a server frame to a frontend event, or `None` when the frame carries no
/// user-visible fact.
pub fn to_ui_event(message: &ServerMessage) -> Option<UiEvent> {
    match message {
        ServerMessage::Notification(notification) => {
            notification_to_event(&notification.method, &notification.params)
        }
        ServerMessage::Request(request) => match request.method.as_str() {
            "approval/request" => Some(UiEvent::ApprovalRequest {
                id: request.id.clone(),
                tool: string_field(&request.params, "toolName").unwrap_or_else(|| "tool".into()),
                reason: string_field(&request.params, "reason"),
            }),
            "user-question/ask" => Some(UiEvent::Question {
                id: request.id.clone(),
                text: question_text(&request.params),
            }),
            _ => Some(UiEvent::Notice {
                text: format!("unsupported runtime request: {}", request.method),
            }),
        },
        ServerMessage::Malformed(line) => Some(UiEvent::Notice {
            text: format!("unreadable runtime output: {line}"),
        }),
        ServerMessage::Closed => None,
    }
}

fn notification_to_event(method: &str, params: &Value) -> Option<UiEvent> {
    match method {
        "session.event" => session_event(&params.get("event").cloned().unwrap_or(Value::Null)),
        "session.status" => string_field(params, "status").map(|status| UiEvent::Status {
            running: status == "running",
        }),
        "session.query.completed" => Some(UiEvent::QueryCompleted {
            final_response: string_field(params, "finalResponse").unwrap_or_default(),
            finish_reason: string_field(params, "finishReason").unwrap_or_default(),
        }),
        "subagent.started" => Some(UiEvent::Notice {
            text: format!(
                "subagent started: {}",
                string_field(params, "childSessionId").unwrap_or_default()
            ),
        }),
        "subagent.finished" => Some(UiEvent::Notice {
            text: format!(
                "subagent finished: {} ({})",
                string_field(params, "childSessionId").unwrap_or_default(),
                string_field(params, "status").unwrap_or_default()
            ),
        }),
        "user-question.cancelled" => Some(UiEvent::Notice {
            text: "runtime cancelled a pending question".into(),
        }),
        _ => None,
    }
}

fn session_event(event: &Value) -> Option<UiEvent> {
    let data = event.get("data").unwrap_or(&Value::Null);
    match string_field(event, "type").as_deref()? {
        "user/message" => Some(UiEvent::User {
            text: message_text(data),
        }),
        "assistant/message" => Some(UiEvent::Assistant {
            text: message_text(data),
        }),
        "assistant/chunk" => {
            let chunk = data.get("chunk").unwrap_or(&Value::Null);
            contents_text(chunk)
                .or_else(|| string_field(chunk, "text"))
                .map(|text| UiEvent::Chunk { text })
        }
        "tool/call" => Some(UiEvent::ToolCall {
            name: string_field(data, "name").unwrap_or_else(|| "tool".into()),
            arguments: string_field(data, "arguments").unwrap_or_default(),
        }),
        "tool/result" => Some(UiEvent::ToolResult {
            text: message_text(data),
            error: data
                .get("error")
                .and_then(|error| string_field(error, "reason")),
        }),
        "turn/end" => Some(UiEvent::TurnEnd {
            reason: reason_text(data.get("reason")),
        }),
        "session/title" => string_field(data, "title").map(|text| UiEvent::Notice { text }),
        "approval/asked" => Some(UiEvent::Notice {
            text: format!(
                "approval requested for {}",
                string_field(data, "toolName").unwrap_or_default()
            ),
        }),
        "approval/decided" => Some(UiEvent::Notice {
            text: format!(
                "approval decided: {}",
                string_field(data, "outcome").unwrap_or_default()
            ),
        }),
        _ => None,
    }
}

fn message_text(data: &Value) -> String {
    data.get("message")
        .and_then(contents_text)
        .or_else(|| contents_text(data))
        .unwrap_or_default()
}

fn contents_text(value: &Value) -> Option<String> {
    if let Some(text) = value.as_str() {
        return Some(text.to_string());
    }
    let blocks = value
        .get("content")
        .and_then(Value::as_array)
        .or_else(|| value.as_array())?;
    let mut parts = Vec::with_capacity(blocks.len());
    for block in blocks {
        match block.get("type").and_then(Value::as_str) {
            Some("text") => parts.push(
                block
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            ),
            Some("image") => parts.push("[image]".to_string()),
            Some(other) => parts.push(format!("[{other}]")),
            None => parts.push(block.to_string()),
        }
    }
    Some(parts.join(""))
}

fn question_text(params: &Value) -> String {
    let Some(questions) = params.get("questions").and_then(Value::as_array) else {
        return "the runtime needs your input".into();
    };
    questions
        .iter()
        .map(|question| {
            string_field(question, "question")
                .or_else(|| string_field(question, "prompt"))
                .or_else(|| string_field(question, "header"))
                .unwrap_or_else(|| question.to_string())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn reason_text(reason: Option<&Value>) -> String {
    match reason {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Object(object)) => string_field(&Value::Object(object.clone()), "reason")
            .or_else(|| string_field(&Value::Object(object.clone()), "kind"))
            .unwrap_or_else(|| Value::Object(object.clone()).to_string()),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

fn string_field(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Notification;
    use serde_json::json;

    fn notification(method: &str, params: Value) -> ServerMessage {
        ServerMessage::Notification(Notification {
            method: method.into(),
            params,
        })
    }

    #[test]
    fn assistant_message_text_is_joined_from_blocks() {
        let message = notification(
            "session.event",
            json!({
                "sessionId": "s1",
                "event": {
                    "type": "assistant/message",
                    "seq": 3,
                    "time": 0,
                    "data": {
                        "turn": 1,
                        "step": 1,
                        "message": { "content": [
                            { "type": "text", "text": "hello " },
                            { "type": "text", "text": "world" }
                        ] }
                    }
                }
            }),
        );
        assert_eq!(
            to_ui_event(&message),
            Some(UiEvent::Assistant {
                text: "hello world".into()
            })
        );
    }

    #[test]
    fn tool_call_keeps_raw_arguments() {
        let message = notification(
            "session.event",
            json!({
                "sessionId": "s1",
                "event": {
                    "type": "tool/call",
                    "seq": 4,
                    "time": 0,
                    "data": { "turn": 1, "step": 1, "callId": "c1", "name": "shell", "arguments": "{\"command\":\"ls\"}" }
                }
            }),
        );
        assert_eq!(
            to_ui_event(&message),
            Some(UiEvent::ToolCall {
                name: "shell".into(),
                arguments: "{\"command\":\"ls\"}".into()
            })
        );
    }

    #[test]
    fn status_mapping_reports_running_and_idle() {
        assert_eq!(
            to_ui_event(&notification(
                "session.status",
                json!({"sessionId":"s1","status":"running"})
            )),
            Some(UiEvent::Status { running: true })
        );
        assert_eq!(
            to_ui_event(&notification(
                "session.status",
                json!({"sessionId":"s1","status":"idle"})
            )),
            Some(UiEvent::Status { running: false })
        );
    }

    #[test]
    fn approval_request_carries_its_id() {
        let message = ServerMessage::Request(crate::protocol::ServerRequest {
            id: json!(7),
            method: "approval/request".into(),
            params: json!({ "sessionId": "s1", "toolName": "shell", "reason": "writes a file" }),
        });
        assert_eq!(
            to_ui_event(&message),
            Some(UiEvent::ApprovalRequest {
                id: json!(7),
                tool: "shell".into(),
                reason: Some("writes a file".into())
            })
        );
    }

    #[test]
    fn unknown_notifications_are_ignored() {
        assert_eq!(to_ui_event(&notification("something.new", json!({}))), None);
    }
}
