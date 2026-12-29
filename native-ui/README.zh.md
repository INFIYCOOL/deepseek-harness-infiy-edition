# 原生前端

[English](README.md) | 中文

DeepSeek Harness 的两个原生前端：

| crate | 前端 | 界面库 |
| --- | --- | --- |
| `crates/dsh-gtk4` | 桌面窗口 | GTK4（`gtk4` 0.9） |
| `crates/dsh-tui` | 终端 | ratatui 0.29，基于 crossterm |
| `crates/dsh-ui-client` | 共享客户端 | 标准进程管道、`serde_json` |

本版本不包含 Electron 应用，也没有自动打开浏览器的启动路径：GTK4 窗口与终端界面是两个交互界面，`dsh --profile headless` 仍是非交互方式。

## 前端如何与 harness 通信

两个前端都是 SDK 运行时的客户端，走 SDK 记录的同一套按行分隔的 JSON-RPC 协议：

```text
native frontend ──stdin (requests)──▶ dsh --profile sdk ──▶ agent loop
                ◀──stdout (frames)──
```

`dsh-ui-client` 负责该协议，因此两个前端都不解析会话日志：

- `transport.rs` 启动运行时、每行写入一个 JSON 对象、按 `id` 匹配响应，并把 `error.code` 呈现为 `ClientError::Rpc`。
- `protocol.rs` 定义握手（`initialize`，`provider` 与 `model` 必填）与帧类型。
- `event.rs` 把运行时通知映射为 `UiEvent`：已提交的用户与助手消息、流式分片、工具调用及结果、运行状态、回合结束、查询完成、审批请求与提问。
- `options.rs` 解析共用的启动参数（`--dsh-home`、`--dsh-bin`、`--dsh-arg`、`--cwd`、`--provider`、`--model`、`--reasoning-effort`、`--max-tokens`、`--session`）。

## 构建与运行

GTK4 需要开发头文件：

```sh
# Debian/Ubuntu
sudo apt-get install libgtk-4-dev pkg-config
# Fedora
sudo dnf install gtk4-devel
```

然后在本目录执行：

```sh
cargo build --workspace
DSH_HOME=~/.dsh ./target/debug/dsh-tui --cwd ~/work
DSH_HOME=~/.dsh ./target/debug/dsh-gtk4 --cwd ~/work
```

`--dsh-bin` 与 `--dsh-arg` 可从检出目录启动运行时，而不是已安装的 `dsh`：

```sh
./target/debug/dsh-tui --dsh-home ~/.dsh --dsh-bin node --dsh-arg /path/to/packages/cli/bin/dsh.js
```

运行时只继承 `DSH_HOME` 与当前环境，回答问题需要 `DEEPSEEK_API_KEY` 或已配置的账号。

## 操作方式

终端：`Enter` 发送，`Esc` 退出，`PgUp`/`PgDn` 滚动，`End` 跟随新输出；审批条用 `y`（允许一次）、`n`（拒绝）或 `Esc`（取消）回答。

窗口：在输入框输入后按 `Enter` 或点击 `Send`；审批请求显示在编辑区上方，可点 `Allow once` 或 `Reject`。

## 本层尚未实现的部分

- 结构化用户提问（`user-question/ask`）会被自动拒绝，记录中会留下拒绝结果。
- 审批结果仅限 `allowed-once`、`rejected` 与 `cancelled`。
- 助手与用户内容中的图片显示为 `[image]` 占位符。

## 测试

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

`tests/transport_e2e.rs` 针对真实子进程运行传输、握手、提交提示与事件映射：即 `crates/dsh-ui-client/tests/fixtures/fake-runtime.mjs` 中的 Node 夹具。它只需要 `PATH` 中有 `node`，不需要 API key。
