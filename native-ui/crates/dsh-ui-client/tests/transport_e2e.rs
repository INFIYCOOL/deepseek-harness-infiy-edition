//! End-to-end transport test against a real child process.
//!
//! The runtime is the Node fixture in `tests/fixtures/fake-runtime.mjs`, so the
//! transport, handshake, prompt submission, and event mapping all run over real
//! pipes without a DeepSeek key.

use std::time::Duration;

use dsh_ui_client::{
    ClientError, HarnessClient, InitializeParams, LaunchConfig, QueryAccepted, UiEvent,
};

fn launch_config() -> LaunchConfig {
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-runtime.mjs");
    LaunchConfig {
        program: "node".into(),
        args: vec![fixture.display().to_string()],
        env: Vec::new(),
        cwd: None,
    }
}

#[test]
fn handshake_prompt_and_event_stream_cross_real_pipes() {
    let init = InitializeParams::new("/tmp", "deepseek-official", "deepseek-v4-flash");
    let (client, events) =
        HarnessClient::connect(launch_config(), init, |_line| {}).expect("connect");
    assert_eq!(client.runtime().name, "deepseek-harness-sdk-runtime");

    let accepted = client.query("main", "ping").expect("query");
    assert_eq!(
        accepted,
        QueryAccepted::Prompt {
            message_id: "m1".into()
        }
    );
    let event = events
        .recv_timeout(Duration::from_secs(5))
        .expect("assistant event");
    assert_eq!(
        event,
        UiEvent::Assistant {
            text: "pong".into()
        }
    );
    client.shutdown();
}

#[test]
fn rpc_errors_surface_with_their_code() {
    let init = InitializeParams::new("/tmp", "deepseek-official", "deepseek-v4-flash");
    let (client, _events) =
        HarnessClient::connect(launch_config(), init, |_line| {}).expect("connect");
    let error = client.resume("missing").expect_err("unknown method");
    match error {
        ClientError::Rpc { code, .. } => assert_eq!(code, -32601),
        other => panic!("unexpected error: {other}"),
    }
    client.shutdown();
}
