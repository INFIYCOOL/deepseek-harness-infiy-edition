---
kind: upgrade-guide
description: "本版本移除 Electron 桌面应用，改由原生 GTK4 与终端前端替代。"
---

# 用原生前端替代桌面应用

[English](guide.md) | 中文

## 变更

本版本移除了 Electron 桌面应用及其打包工作流。`apps/desktop`、`apps/desktop-host` 与 `apps/desktop-publisher` 已不存在，`desktop` 不再是保留的 profile 名称，`build:desktop`、`dev:desktop`、`start:desktop`、`package:desktop*` 与 `upload:*` 脚本已删除。

替代者是 [`native-ui/`](../../../native-ui/README.md) 中的两个原生前端：GTK4 窗口（`dsh-gtk4`）与 ratatui 终端界面（`dsh-tui`）。两者都是 SDK 运行时的客户端，并共用同一个协议客户端。

## 迁移

1. 用 `native-ui/` 下的 `cargo run -p dsh-gtk4` 取代 `pnpm run dev:desktop`。
2. 用你自己发行版的打包流程取代 `pnpm run package:desktop*` 与 `upload:*` 脚本；本仓库不再构建安装包。
3. 依赖保留 `desktop` profile 名称的配置照常使用该名称；启动器不再拒绝它。
4. 以安装桌面包方式运行自动化流程的用户，请改用原生前端或 `dsh --profile headless`。

## 限制

- 原生前端覆盖单个会话记录、流式文本、工具调用与权限请求。设置、插件市场、终端面板与远程连接仍属于 Web UI 的功能。
- 两个原生前端都会拒绝结构化用户提问。
