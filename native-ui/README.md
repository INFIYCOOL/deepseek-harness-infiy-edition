# Native frontends

English | [中文](README.zh.md)

Two native frontends for DeepSeek Harness:

| Crate | Frontend | Toolkit |
| --- | --- | --- |
| `crates/dsh-gtk4` | desktop window | GTK4 (`gtk4` 0.9) |
| `crates/dsh-tui` | terminal | ratatui 0.29 over crossterm |
| `crates/dsh-ui-client` | shared client | std process pipes, `serde_json` |

This edition ships no Electron application and no browser-opening launch path: the GTK4 window and the terminal UI are the two interactive surfaces, and `dsh --profile headless` remains the non-interactive one.

## How a frontend talks to the harness

Both frontends are clients of the SDK runtime over the same newline-delimited JSON-RPC protocol the SDK documents:

```text
native frontend ──stdin (requests)──▶ dsh --profile sdk ──▶ agent loop
                ◀──stdout (frames)──
```

`dsh-ui-client` owns that protocol so neither frontend parses session logs:

- `transport.rs` spawns the runtime, writes one JSON object per line, matches responses by `id`, and surfaces `error.code` as `ClientError::Rpc`.
- `protocol.rs` carries the handshake (`initialize`, with `provider` and `model` required) and the frame types.
- `event.rs` maps runtime notifications to `UiEvent`: committed user and assistant messages, streamed chunks, tool calls and results, run status, turn ends, query completion, approval requests, and questions.
- `options.rs` parses the shared launch flags (`--dsh-home`, `--dsh-bin`, `--dsh-arg`, `--cwd`, `--provider`, `--model`, `--reasoning-effort`, `--max-tokens`, `--session`).

## Build and run

GTK4 needs the development headers:

```sh
# Debian/Ubuntu
sudo apt-get install libgtk-4-dev pkg-config
# Fedora
sudo dnf install gtk4-devel
```

Then, from this directory:

```sh
cargo build --workspace
DSH_HOME=~/.dsh ./target/debug/dsh-tui --cwd ~/work
DSH_HOME=~/.dsh ./target/debug/dsh-gtk4 --cwd ~/work
```

`--dsh-bin` and `--dsh-arg` launch the runtime from a checkout instead of an installed `dsh`:

```sh
./target/debug/dsh-tui --dsh-home ~/.dsh --dsh-bin node --dsh-arg /path/to/packages/cli/bin/dsh.js
```

The runtime inherits only `DSH_HOME` plus the ambient environment, and needs `DEEPSEEK_API_KEY` or a configured account to answer a prompt.

## Controls

Terminal: `Enter` sends, `Esc` quits, `PgUp`/`PgDn` scroll, `End` follows new output, and an approval bar answers with `y` (allow once), `n` (reject), or `Esc` (cancel).

Window: type in the entry and press `Enter` or `Send`; approvals appear above the composer with `Allow once` and `Reject`.

## Answers this layer does not implement yet

- Structured user questions (`user-question/ask`) are declined automatically; the transcript records the decline.
- Approval outcomes are limited to `allowed-once`, `rejected`, and `cancelled`.
- Images in assistant and user content appear as `[image]` placeholders.

## Tests

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

`tests/transport_e2e.rs` runs the transport, handshake, prompt submission, and event mapping against a real child process: the Node fixture in `crates/dsh-ui-client/tests/fixtures/fake-runtime.mjs`. It needs `node` on `PATH` and no API key.
