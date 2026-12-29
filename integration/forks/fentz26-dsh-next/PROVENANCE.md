# Provenance

This directory is a source snapshot of an external DeepSeek Harness plugin repository. It is not a workspace member and does not participate in this repository's build, typecheck, or tests.

| Field | Value |
| --- | --- |
| Repository | `https://github.com/fentz26/dsh-next` |
| Default branch | `main` |
| Commit | `fbf6c513316d` |
| Snapshot date | 2026-12-29 |
| License | MIT (`LICENSE` in this directory, copyright 2026 fentz) |
| Included | `README.md`, `SECURITY.md`, `docs/`, `packages/`, `crates/`, `benches/`, `package.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `rust-toolchain.toml`, `tsconfig.json`, `.gitignore` |
| Excluded | `.git`, `.github` |

The repository describes itself as an out-of-tree performance layer: TypeScript adapters over existing Cordis seams plus a Rust napi-rs byte journal where benchmarks justify it. Port its packages against this tree's current plugin contracts; do not copy its `pnpm-lock.yaml` or workspace file into this repository.
