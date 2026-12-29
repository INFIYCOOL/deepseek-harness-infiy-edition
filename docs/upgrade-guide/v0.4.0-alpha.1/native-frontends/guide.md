---
kind: upgrade-guide
description: "The Electron Desktop application is removed; native GTK4 and terminal frontends replace it."
---

# Use a native frontend instead of the Desktop application

English | [中文](guide.zh.md)

## Change

The Electron Desktop application and its packaging workflows are removed from this edition. `apps/desktop`, `apps/desktop-host`, and `apps/desktop-publisher` no longer exist, the `desktop` profile name is no longer reserved, and the `build:desktop`, `dev:desktop`, `start:desktop`, `package:desktop*`, and `upload:*` scripts are gone.

Two native frontends in [`native-ui/`](../../../native-ui/README.md) take their place: a GTK4 window (`dsh-gtk4`) and a ratatui terminal UI (`dsh-tui`). Both are clients of the SDK runtime and share one protocol client.

## Migration

1. Replace `pnpm run dev:desktop` with `cargo run -p dsh-gtk4` from `native-ui/`.
2. Replace `pnpm run package:desktop*` and the `upload:*` scripts with the packaging pipeline of your own distribution; this repository no longer builds installers.
3. Profiles that relied on the reserved `desktop` profile name keep working under that name; the launcher no longer rejects it.
4. Automation that installed the Desktop package switches to a native frontend or to `dsh --profile headless`.

## Limits

- The native frontends cover one session transcript, streaming text, tool calls, and permission requests. Settings, plugin market, terminal panels, and remote connections remain Web UI surfaces.
- Structured user questions are declined by both native frontends.
