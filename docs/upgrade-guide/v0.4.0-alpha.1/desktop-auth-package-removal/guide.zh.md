---
kind: upgrade-guide
description: "随 Desktop 应用移除而删除已发布的 `@deepseek-ai/dsh-host-authentication-desktop` 包。"
---

# 替换 Desktop 认证提供方

[English](guide.md) | 中文

## 变更

`@deepseek-ai/dsh-host-authentication-desktop` 不再发布。它校验的是已删除的 Desktop Host 传给私有子进程的凭据，在 profile、bundle 与 Web 应用中从来没有消费者。`ctx.connection.authentication` 现在只有一个随附实现：`@deepseek-ai/dsh-host-authentication-token`。

## 迁移

1. 从依赖中删除该包。
2. 删除仍在挂载它的 patch 中的 Loader 行；指向缺失包的行会使启动失败。
3. 服务端调用方改用 `host-authentication-token`：它打印带 token 的入口 URL，并接受该 token 作为连接凭据。
4. 需要自有校验器的私有通道部署，在自己的包中通过 `ctx.connection.authentication` 注册。
