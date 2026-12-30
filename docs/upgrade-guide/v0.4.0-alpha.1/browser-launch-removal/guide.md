---
kind: upgrade-guide
description: "`dsh web` no longer opens a browser; the `--no-open` flag and the `openBrowser` setting are removed."
---

# Open the Web URL yourself

English | [中文](guide.zh.md)

## Change

`dsh web` and `pnpm run start:web` print the tokenized entry URL and never launch a browser. The `--no-open` flag is removed, so passing it now reaches the Web app as an unknown argument and fails the launch. The WebApp `openBrowser` Config field is removed with it, and `webserver/entry-url` entries carry only `label` and `url`: a listener that still returns `open` contributes a value no consumer reads.

The startup line is unchanged. It still prints after the Loader tree settles, and it still needs no browser to appear.

## Migration

1. Delete `--no-open` from scripts, overlays, `cordis.yml` rows, and CI steps that start `dsh web`.
2. Delete `openBrowser` from a `web-runtime` row that sets it; `printUrl` remains.
3. Open the printed URL with your own tooling: an SSH client or editor forwards the port, a supervisor scrapes the `dsh web:` line, or a native frontend replaces the browser entirely.
4. Automation that waited for the `dsh web: opening the default browser` line waits for the `dsh web:` line instead.
