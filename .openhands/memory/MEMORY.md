# Project memory — deepseek-harness-infiy-edition

## Environment quirks (costly to rediscover)
- Sandbox restarts wipe `$HOME` toolchains and apt packages, and later runs may be non-root (uid 10001), so `libgtk-4-dev` cannot be reinstalled. Rust must be reinstalled via rustup into `~/.cargo`; `cargo`/`clippy` then work, GTK4 crates do not.
- `pnpm` is not on PATH; `corepack pnpm` works. Git hooks (lefthook pre-push) shell out to bare `pnpm`, so create `~/.local/bin/pnpm` → `exec corepack pnpm "$@"` and put it on PATH, otherwise every push fails with `pnpm: not found`.
- Push auth: `git push` prompts for a username. Use `GIT_TERMINAL_PROMPT=0 git push https://x-access-token:$GITHUB_TOKEN@github.com/...`; credential helpers are not configured.
- Pre-commit hooks are slow enough to hit tool timeouts; `--no-verify` plus an explicit gate run is the practical path.

## Repository facts
- Deleting `apps/desktop*` is not a local edit: `scripts/cua-helper/*` (macOS signing/notarization), `scripts/release/publish.ts` (CUA-helper tarball verification), `scripts/shipped-locales.spec.ts`, `scripts/optional-bundles.spec.ts`, Web e2e specs, and the `apps/desktop` entries in `tsconfig.host.json`/`tsconfig.client.json` all depend on it. Removing those tsconfig entries also drops the client `.tsx` surface, which surfaces as ~120 TS6307/TS6142 errors in `packages/client/ui-primitives`.
- Doc gates that reject vendored third-party trees: `verify-repository-references` (commit ids), `verify-concrete-terms` (banned words), `verify-translation-pairing` (unpaired bilingual docs). Each has a path-prefix exclusion list; `integration/forks/` is excluded in all three.
- Bilingual docs need a language switcher line and byte-identical code blocks, or `verify-translation-pairing` fails.
- The five forks share no git history with this repo's base, so integration is path-by-path porting, not merging.

## Delivered
- `feat/native-first` (PR #1, draft): `native-ui/` Rust workspace (dsh-ui-client / dsh-tui / dsh-gtk4) + `integration/forks/` pinned fork sources.
- `wip/electron-removal` (branch only): in-progress Electron teardown; typecheck red.
