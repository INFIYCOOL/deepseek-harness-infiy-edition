---
kind: upgrade-guide
description: "`dsh web` 不再打开浏览器；`--no-open` flag 与 `openBrowser` 配置项已移除。"
---

# 自行打开 Web URL

[English](guide.md) | 中文

## 变更

`dsh web` 与 `pnpm run start:web` 只打印带 token 的入口 URL，绝不启动浏览器。`--no-open` flag 已移除，再传入它会被 Web 应用当作未知参数并导致启动失败。WebApp 的 `openBrowser` Config 字段随之移除，`webserver/entry-url` 条目只携带 `label` 与 `url`：仍返回 `open` 的监听器贡献的字段不再有消费者。

启动日志行保持不变：它仍在 Loader 配置树结算后打印，且打印不需要浏览器。

## 迁移

1. 从启动 `dsh web` 的脚本、overlay、`cordis.yml` 行与 CI 步骤中删除 `--no-open`。
2. 从设置它的 `web-runtime` 行中删除 `openBrowser`；`printUrl` 保留。
3. 用你自己的工具打开打印出的 URL：SSH 客户端或编辑器转发端口，监督方抓取 `dsh web:` 行，或用原生前端完全替代浏览器。
4. 等待 `dsh web: opening the default browser` 行的自动化改为等待 `dsh web:` 行。
