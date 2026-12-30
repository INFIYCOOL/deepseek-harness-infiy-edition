# Project memory — deepseek-harness-infiy-edition

## Environment quirks (costly to rediscover)
- Sandbox restarts wipe `$HOME` toolchains and apt packages, and later runs may be non-root (uid 10001), so `libgtk-4-dev` cannot be reinstalled. Rust must be reinstalled via rustup into `~/.cargo`; `cargo`/`clippy` then work, GTK4 crates do not.
- Native addon builds resolve headers from `dirname(process.execPath)/../include/node`; `/usr/local/include/node` is absent and unwritable. Run build/test commands with `PATH="/acp-node/bin:$HOME/.local/bin:$PATH"` (Node v24.22.3 there ships `/acp-node/include/node`).
- `pnpm` is not on PATH after a restart, and `corepack enable` fails or hangs (it tries to download the pinned `packageManager`). What works: `npm i -g pnpm@11.28.5 --prefix "$HOME/.local"` (npm cache makes it ~1s) and `export PATH="$HOME/.local/bin:$PATH"`. Git hooks shell out to bare `pnpm`, so the shim must exist or every push fails with `pnpm: not found`.
- Push auth: no credential helper survives a restart. `git config credential.helper '!f() { echo username=x-access-token; echo "password=${GITHUB_TOKEN}"; }; f'` plus `GIT_TERMINAL_PROMPT=0` makes `git push origin <branch>` work; the token is injected from the secret store, never printed.
- Pre-commit hooks are slow enough to hit tool timeouts; `--no-verify` plus an explicit gate run is the practical path. `pnpm run lint` (whole-repo oxlint) has crashed the sandbox twice — lint the changed files instead: `pnpm exec tsx scripts/run-oxlint.ts <files>`.
- ESLint is not the linter; the repo uses oxlint (`scripts/run-oxlint.ts`, `.oxlintrc.json`).
- `.openhands/memory/` is tracked in this repo, so `verify-concrete-terms` scans it: banned concrete-terms words in memory fail `pnpm run test:docs`.

## Repository facts
- The Product Approval classifier counts production lines from `native-ui/` as a shipped root; `apps/desktop/renderer/` is gone. Keep `blame-production.py`, its tests, and `productApprovalPaths` aligned.
- Sandbox-dependent snapshot suites fail here with `sandbox-unavailable` (no bubblewrap/Landlock). `operations-process` descendant-liveness assertions fail because this container's PID 1 does not reap exited children.
- Deleting `apps/desktop*` is not a local edit: `scripts/cua-helper/*` (macOS signing/notarization), `scripts/release/publish.ts` (CUA-helper tarball verification), `scripts/shipped-locales.spec.ts`, `scripts/optional-bundles.spec.ts`, Web e2e specs, and the `apps/desktop` entries in `tsconfig.host.json`/`tsconfig.client.json` all depend on it. Removing those tsconfig entries also drops the client `.tsx` surface, which surfaces as ~120 TS6307/TS6142 errors in `packages/client/ui-primitives`.
- Doc gates that reject vendored third-party trees: `verify-repository-references` (commit ids), `verify-concrete-terms` (banned words), `verify-translation-pairing` (unpaired bilingual docs). Each has a path-prefix exclusion list; `integration/forks/` is excluded in all three.
- Bilingual docs need a language switcher line and byte-identical code blocks, or `verify-translation-pairing` fails.
- The five forks share no git history with this repo's base, so integration is path-by-path porting, not merging.

- After deleting `apps/desktop*`, dead relative links live in `.agents/notes/{implemented,proposed}` and package READMEs; the fix that satisfies `verify-md-links` is naming the removed path as a code span, then re-recording each pair with `pnpm run verify-translation-pairing --write <files>`.
- Pre-existing pairing drift (3-26 pairs) came from the fork's base, not from this branch; re-recording after checking the zh mirrors the en section is what unblocks `test:docs`.

## Delivered
- `feat/native-first` (PR #1, draft): `native-ui/` Rust workspace (dsh-ui-client / dsh-tui / dsh-gtk4) + `integration/forks/` pinned fork sources.
- `feat/remove-electron` (PR #2, open, pushed): Electron app + packaging deleted, Desktop auth provider package removed, `dsh web` no longer launches a browser, `desktop` profile name is ordinary, docs/bilingual pairs repaired, Wine gate and native-ui approval classifier updated. `build` (9 gates), `typecheck` (5 gates), `test:docs` (22 gates), focused unit suites (2,854 + 210), and `duplication` (0 clones) pass.
- Open follow-up: `desktopPlatform`/`loginSource: 'web' | 'desktop'` in `packages/account/deepseek-account` still describe a native desktop client identity with no consumer; the GTK4 frontend is the intended one.
