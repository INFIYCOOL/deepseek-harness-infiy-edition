//! Newline-delimited JSON-RPC 2.0 transport over a child process.
//!
//! The runtime writes one JSON object per line to stdout and reads the same
//! from stdin (`packages/sdk/protocol`). Requests are correlated by id, while
//! notifications and server-to-client requests are forwarded to the frontend.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};

use crate::protocol::{ServerMessage, ServerRequest};

/// Failure of one JSON-RPC call or of the transport itself.
#[derive(Debug)]
pub enum ClientError {
    /// The child process could not be started or written to.
    Io(std::io::Error),
    /// The runtime answered with a JSON-RPC error object.
    Rpc {
        /// JSON-RPC error code.
        code: i64,
        /// Runtime-provided message.
        message: String,
        /// Runtime-provided error data.
        data: Option<Value>,
    },
    /// The runtime wrote a line that is not a JSON-RPC frame.
    Protocol(String),
    /// No response arrived before the caller's deadline.
    Timeout {
        /// Method whose response timed out.
        method: String,
        /// Waited duration.
        waited: Duration,
    },
    /// The runtime exited before answering.
    Closed,
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "runtime I/O error: {err}"),
            Self::Rpc { code, message, .. } => write!(f, "runtime error {code}: {message}"),
            Self::Protocol(line) => write!(f, "invalid JSON-RPC frame: {line}"),
            Self::Timeout { method, waited } => {
                write!(f, "{method} timed out after {:?}", waited)
            }
            Self::Closed => write!(f, "runtime closed the connection"),
        }
    }
}

impl std::error::Error for ClientError {}

impl From<std::io::Error> for ClientError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

type Pending = Arc<Mutex<HashMap<i64, mpsc::Sender<Result<Value, ClientError>>>>>;

/// How to launch the runtime process.
#[derive(Debug, Clone)]
pub struct LaunchConfig {
    /// Executable to run, for example `dsh`.
    pub program: String,
    /// Arguments, for example `--profile sdk`.
    pub args: Vec<String>,
    /// Extra environment variables; `DSH_HOME` must be among them.
    pub env: Vec<(String, String)>,
    /// Working directory of the runtime process.
    pub cwd: Option<String>,
}

impl LaunchConfig {
    /// Launch `dsh --profile sdk` with an explicit Harness home.
    pub fn sdk(dsh_home: impl Into<String>) -> Self {
        Self {
            program: "dsh".into(),
            args: vec!["--profile".into(), "sdk".into()],
            env: vec![("DSH_HOME".into(), dsh_home.into())],
            cwd: None,
        }
    }
}

struct Transport {
    child: Mutex<Child>,
    stdin: Mutex<ChildStdin>,
    next_id: AtomicI64,
    pending: Pending,
}

/// Outcome of a transport call that also carries the receiver of server messages.
pub struct Connection {
    transport: Arc<Transport>,
    events: mpsc::Receiver<ServerMessage>,
    stderr_reader: Option<thread::JoinHandle<()>>,
}

impl Connection {
    /// Spawn the runtime and start reading its stdout and stderr.
    ///
    /// `on_stderr` receives every stderr line the runtime writes; fatal reports
    /// and startup diagnostics arrive there, never on stdout.
    pub fn spawn(
        config: &LaunchConfig,
        mut on_stderr: impl FnMut(&str) + Send + 'static,
    ) -> Result<Self, ClientError> {
        let mut command = Command::new(&config.program);
        command
            .args(&config.args)
            .envs(config.env.iter().map(|(k, v)| (k.clone(), v.clone())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = &config.cwd {
            command.current_dir(cwd);
        }
        let mut child = command.spawn()?;
        let stdin = child.stdin.take().ok_or(ClientError::Closed)?;
        let stdout = child.stdout.take().ok_or(ClientError::Closed)?;
        let stderr = child.stderr.take();

        let (events_tx, events_rx) = mpsc::channel();
        let pending: Pending = Arc::new(Mutex::new(HashMap::new()));

        let reader_events = events_tx.clone();
        let reader_pending = Arc::clone(&pending);
        thread::Builder::new()
            .name("dsh-ui-stdout".into())
            .spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    if line.trim().is_empty() {
                        continue;
                    }
                    dispatch_line(&line, &reader_pending, &reader_events);
                }
                let _ = reader_events.send(ServerMessage::Closed);
            })?;

        let stderr_reader = match stderr {
            Some(stderr) => Some(thread::Builder::new().name("dsh-ui-stderr".into()).spawn(
                move || {
                    for line in BufReader::new(stderr).lines() {
                        match line {
                            Ok(line) => on_stderr(&line),
                            Err(_) => break,
                        }
                    }
                },
            )?),
            None => None,
        };

        Ok(Self {
            transport: Arc::new(Transport {
                child: Mutex::new(child),
                stdin: Mutex::new(stdin),
                next_id: AtomicI64::new(1),
                pending,
            }),
            events: events_rx,
            stderr_reader,
        })
    }

    /// Send one request and wait at most `timeout` for its result.
    pub fn call(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, ClientError> {
        let id = self.transport.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        self.transport
            .pending
            .lock()
            .expect("pending map poisoned")
            .insert(id, tx);
        let frame = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        if let Err(err) = self.transport.write_frame(&frame) {
            self.transport
                .pending
                .lock()
                .expect("pending map poisoned")
                .remove(&id);
            return Err(err);
        }
        match rx.recv_timeout(timeout) {
            Ok(result) => result,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                self.transport
                    .pending
                    .lock()
                    .expect("pending map poisoned")
                    .remove(&id);
                Err(ClientError::Timeout {
                    method: method.to_string(),
                    waited: timeout,
                })
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(ClientError::Closed),
        }
    }

    /// Answer a server-to-client request with a result.
    pub fn respond(&self, id: &Value, result: Value) -> Result<(), ClientError> {
        self.transport
            .write_frame(&json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    /// Answer a server-to-client request with a JSON-RPC error.
    pub fn respond_error(&self, id: &Value, code: i64, message: &str) -> Result<(), ClientError> {
        self.transport.write_frame(&json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message },
        }))
    }

    /// Take the receiver of unrouted server messages.
    pub fn take_events(&mut self) -> mpsc::Receiver<ServerMessage> {
        std::mem::replace(&mut self.events, mpsc::channel().1)
    }

    /// Stop the runtime: ask it to shut down, then reap the process.
    pub fn shutdown(mut self) {
        let _ = self.call("shutdown", Value::Null, Duration::from_secs(10));
        let mut child = self.transport.child.lock().expect("child poisoned");
        let _ = child.kill();
        let _ = child.wait();
        if let Some(handle) = self.stderr_reader.take() {
            let _ = handle.join();
        }
    }
}

impl Transport {
    fn write_frame(&self, frame: &Value) -> Result<(), ClientError> {
        let mut stdin = self.stdin.lock().expect("stdin poisoned");
        let mut line =
            serde_json::to_vec(frame).map_err(|err| ClientError::Protocol(err.to_string()))?;
        line.push(b'\n');
        stdin.write_all(&line)?;
        stdin.flush()?;
        Ok(())
    }
}

fn dispatch_line(line: &str, pending: &Pending, events: &mpsc::Sender<ServerMessage>) {
    let frame: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(_) => {
            let _ = events.send(ServerMessage::Malformed(line.to_string()));
            return;
        }
    };
    let has_result = frame.get("result").is_some() || frame.get("error").is_some();
    if let (Some(id), true) = (frame.get("id").and_then(Value::as_i64), has_result) {
        let waiter = pending.lock().expect("pending map poisoned").remove(&id);
        if let Some(waiter) = waiter {
            let _ = waiter.send(frame_result(&frame));
            return;
        }
    }
    match frame.get("method").and_then(Value::as_str) {
        Some(method) => {
            let params = frame.get("params").cloned().unwrap_or(Value::Null);
            let message = match frame.get("id") {
                Some(id) => ServerMessage::Request(ServerRequest {
                    id: id.clone(),
                    method: method.to_string(),
                    params,
                }),
                None => ServerMessage::Notification(crate::protocol::Notification {
                    method: method.to_string(),
                    params,
                }),
            };
            let _ = events.send(message);
        }
        None => {
            let _ = events.send(ServerMessage::Malformed(line.to_string()));
        }
    }
}

fn frame_result(frame: &Value) -> Result<Value, ClientError> {
    match frame.get("error") {
        Some(error) => Err(ClientError::Rpc {
            code: error.get("code").and_then(Value::as_i64).unwrap_or(0),
            message: error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown runtime error")
                .to_string(),
            data: error.get("data").cloned(),
        }),
        None => Ok(frame.get("result").cloned().unwrap_or(Value::Null)),
    }
}
