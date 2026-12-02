# AGENTS.md

Conventions and commands for working in this repository.

## Structure

- `README.md` — GitHub profile README (the repo is the `hieudoanm` profile repo content)
- `assets/` — static assets; `branding/` holds README images and SVGs;
  `svg-to-png.sh` regenerates PNGs
- `scripts/shell/` — standalone Bash utilities (self-contained, executable)
- `crates/` — Cargo workspace: `harness` (MCP client + LLM agent loop;
  `hieudoanm-tools` also serves the toolbox commands under `src/tools/`)
- `packages/landing` — Next.js 16 static-export linktree
  (`@hieudoanm/landing`) → GitHub Pages at `https://hieudoanm.github.io/hieudoanm/`
- `notes/` — design rules and other notes (`ai-unslop-design.md`)

The personal site lives in the sibling repo `hieudoanm.github.io`
(`packages/landing`, deployed to `https://hieudoanm.github.io/`).

## Commands

```sh
make crates-build    # cargo build --workspace
make harness-build   # cargo build --release -p harness
make harness-run     # cargo run -p harness -- <args>

pnpm install         # JS workspace deps (packages/landing)
pnpm dev             # landing dev server via turbo
pnpm build           # turbo build (static export → packages/landing/out)
pnpm lint / typecheck / test / format
```

Regenerate branding PNGs: `./assets/svg-to-png.sh` (requires
`brew install librsvg`); `packages/landing/public/` copies of
`assets/branding/` must be re-copied when the brand changes.

Rust crates live in the `crates/` Cargo workspace — build with
`cargo build -p harness` from the repo root. Per-package conventions live in
`packages/landing/AGENTS.md`.

## Conventions

- Follow `notes/ai-unslop-design.md` for anything user-facing.
- External links use `target="_blank" rel="noopener noreferrer"`.

## Validation

`cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
and `cargo test --all-targets` (see `.github/workflows/ci.yaml`); landing:
`pnpm lint` + `pnpm typecheck` + `pnpm build` (static export must produce
`packages/landing/out/`).
