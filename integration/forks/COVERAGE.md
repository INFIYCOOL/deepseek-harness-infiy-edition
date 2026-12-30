# Fork coverage in this branch

This file answers one question: which of the repositories named in the two inventory documents, and which of the five combined forks, are actually present in this tree.

Every row was checked against the working tree, not against the intent recorded in [`manifest.json`](manifest.json).

## The five combined sources

| Source | Head commit | Disposition | What the manifest keeps | Present here |
| --- | --- | --- | --- | --- |
| [`jasonkneen/deepseek-harness-plus`](https://github.com/jasonkneen/deepseek-harness-plus) | `91474bc4c19d` | port | `packages/llm/llm-engine`, `packages/bundle/multi-provider`, its provider examples | No: none of the three paths exists |
| [`xue-ding-e/DSH-Next`](https://github.com/xue-ding-e/DSH-Next) | `2a3991cddae2` | port | Session mailbox (`interaction/session-mailbox`, `api/session-mailbox-controller`, `client/ui-session-mailbox`), Session search, the weekly upstream-sync workflow | No: the mailbox packages and the sync workflow are absent. `packages/experimental/session-search` is upstream's own package, not this port |
| [`anywhere-labs/dsh-desktop`](https://github.com/anywhere-labs/dsh-desktop) | `1144825985ca` | reference only | Plugin-market packaging reference, window and profile architecture notes | No dedicated record; only the pinned entry in `manifest.json` |
| [`fentz26/dsh-next`](https://github.com/fentz26/dsh-next) | `fbf6c513316d` | import | The whole out-of-tree plugin set and its benchmarks | **Yes**, vendored under [`fentz26-dsh-next/`](fentz26-dsh-next/): `checkpoint-replay`, `descriptor-store`, `journal`, `native`, `paged-history`, `persistence-worker`, `benches` |
| [`clear2x/openbrowserharness`](https://github.com/clear2x/openbrowserharness) | `c5fe20b42193` | reference only | `browser/browser`, `browser/tool-browser`, native and PTC tool executors, computer-use providers | No: `packages/browser/` does not exist. `packages/browser-use/` and `packages/computer-use/` are upstream's own groups |

One of five is included. The other four are pinned records with a port plan; no package from them is in the tree, and none of them shares history with this repository's base commit, so no git merge can supply them later.

The repository name in the task description, `clear2x/openbrowserharnes`, is `clear2x/openbrowserharness` in `manifest.json` and on GitHub.

## The two inventory documents

| Document | What it records | Repositories | Overlap with the five sources |
| --- | --- | --- | --- |
| [`DSH-Forks-Ahead-of-Upstream-FINAL.md`](../../DSH-Forks-Ahead-of-Upstream-FINAL.md) | Every fork in a 1,001-repository snapshot, compared against `deepseek-ai:master`, plus five high-starred supplemental forks | 40 unique rows: 35 with a positive `ahead_by`, 5 supplemental | None |
| [`DSH-Repositories-Ahead-of-Upstream.md`](../../DSH-Repositories-Ahead-of-Upstream.md) | The same census restricted to the repositories confirmed ahead of upstream | 40 rows | None |

Neither document names `jasonkneen/deepseek-harness-plus`, `xue-ding-e/DSH-Next`, `anywhere-labs/dsh-desktop`, `fentz26/dsh-next`, or `clear2x/openbrowserharness`. They are two different sets: the documents count every fork that moved ahead of upstream, and this branch combines five forks chosen for their features, two of which are not on GitHub's fork network at all.

So "included" cannot mean "all 40 rows are in this tree". None of those 40 is in this tree, and the branch does not claim them: they are candidates for future ports, and the second document states that its 40 rows are a verified-so-far list rather than the full census.

## Checking a row yourself

```sh
git ls-tree -d --name-only HEAD:packages/bundle | grep multi-provider   # empty: not ported
ls integration/forks/fentz26-dsh-next/packages                           # the one vendored source
```
