---
kind: upgrade-guide
description: "The published `@deepseek-ai/dsh-host-authentication-desktop` package is removed with the Desktop application."
---

# Replace the Desktop authentication provider

English | [中文](guide.zh.md)

## Change

`@deepseek-ai/dsh-host-authentication-desktop` no longer publishes. It verified a credential the deleted Desktop Host passed to its private child process and never had a consumer in a profile, a bundle, or the Web application. `ctx.connection.authentication` now has one shipped implementation, `@deepseek-ai/dsh-host-authentication-token`.

## Migration

1. Remove the package from your dependencies.
2. Remove its Loader row from any patch that mounted it; a row naming a missing package fails the launch.
3. Server-side callers authenticate with `host-authentication-token`, which prints a tokenized entry URL and accepts that token as the connection credential.
4. A private-channel deployment that needs its own verifier registers one through `ctx.connection.authentication` in its own package.
