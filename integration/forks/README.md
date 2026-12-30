# Fork combination baseline

This directory records the five DeepSeek Harness forks this branch combines, the exact commit of each one, what each fork contributes, and what was done with that contribution.

## Why this is a pinned combination, not a git merge

A merge needs shared history. Four of the five sources do not share any history with this repository's base commit `e018ed8b99eca2bef24dcd5299146e4e9ab002c4`:

| Source | Default branch | Head | Ancestry with the base commit | Commits ahead |
| --- | --- | --- | --- | --- |
| [`jasonkneen/deepseek-harness-plus`](https://github.com/jasonkneen/deepseek-harness-plus) | `master` | `91474bc4c19d` | diverged, base present | 14 (15,468 behind) |
| [`xue-ding-e/DSH-Next`](https://github.com/xue-ding-e/DSH-Next) | `main` | `2a3991cddae2` | no common ancestor | not comparable |
| [`anywhere-labs/dsh-desktop`](https://github.com/anywhere-labs/dsh-desktop) | `master` | `1144825985ca` | base commit absent from its history | not comparable |
| [`fentz26/dsh-next`](https://github.com/fentz26/dsh-next) | `main` | `fbf6c513316d` | unrelated out-of-tree plugin repository | not comparable |
| [`clear2x/openbrowserharness`](https://github.com/clear2x/openbrowserharness) | `main` | `c5fe20b42193` | base commit absent from its history | not comparable |

`git merge` on an unrelated history produces a tree of conflict markers and duplicate package trees, not a working harness. Each fork is also pinned to a different upstream generation: `deepseek-harness-plus` is 15,468 commits behind this tree, so its packages no longer match the current plugin contracts. Porting is therefore per-path work with the current tree as the only base.

[`manifest.json`](manifest.json) is the machine-readable record: repository, default branch, head commit, ancestry verdict, candidate package paths, the parts to keep, and the parts to drop.

[`COVERAGE.md`](COVERAGE.md) checks that record against the working tree: it names which of the five sources is actually included and which keeps are still absent.

## What each source contributes

| Source | Keep | Drop |
| --- | --- | --- |
| `deepseek-harness-plus` | `packages/llm/llm-engine` (Claude Code and Codex as engine providers), `packages/bundle/multi-provider` (Gemini, MiniMax, Kimi, key-based Claude), its provider examples | its Electron `apps/desktop` shell |
| `DSH-Next` | Session mailbox (`interaction/session-mailbox`, `api/session-mailbox-controller`, `client/ui-session-mailbox`), Session search (`session-search/*`), the weekly three-way upstream sync workflow | its Windows installer and desktop shell |
| `dsh-desktop` | plugin-market packaging reference, window and profile architecture notes | its Electron/Tauri shell, installers and update feeds |
| `dsh-next` | the whole out-of-tree plugin set: byte journal, paged history, checkpoint replay, persistence worker, descriptor store, native napi journal and its benchmark harness | nothing |
| `openbrowserharness` | browser automation (`browser/browser`, `browser/tool-browser`), native and PTC tool executors, computer-use providers | its MV3 browser-extension app |

`dsh-next` is vendored whole in [`fentz26-dsh-next/`](fentz26-dsh-next/) because it is small, self-contained, MIT licensed, and explicitly designed as an out-of-tree plugin set. It is a source snapshot: it is not a workspace member, it does not build here yet, and its `PROVENANCE.md` names the commit it came from.

The other four stay pinned rather than vendored: each is 150 MB to 1.7 GB of history with a different upstream generation, so the useful unit is a named package path, not the repository.

## Refreshing a pinned source

`sync-forks.sh` materializes the pinned sources outside the working tree:

```sh
integration/forks/sync-forks.sh            # every source, shallow, into .work/
integration/forks/sync-forks.sh dsh-next   # one source
```

Each checkout lands in `integration/forks/.work/<id>` (git-ignored) at the commit recorded in `manifest.json`. Diff a checkout against this tree to see the real delta:

```sh
diff -r integration/forks/.work/dsh-next/packages/journal packages/session/session-persistence-jsonl
```

## Porting order

1. `dsh-next` performance packages, which attach to existing seams (`ctx.sessionPersistence`, `ctx.subprocess`) without changing the agent loop.
2. `deepseek-harness-plus` providers: `llm-engine` first because engine providers add a provider route, then `multi-provider`, which is configuration over the same seam.
3. `DSH-Next` session search and mailbox, which need the Session projections and client surfaces together.
4. `openbrowserharness` automation, which is a tool surface and stays independent of the frontends.
5. `dsh-desktop` market packaging, last, because it depends on a shipped desktop product this branch no longer has.

Each step lands with its own tests and recorded-session snapshot; a port is not complete until it passes `pnpm run typecheck` and the focused package tests.
