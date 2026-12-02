# 04 — Architecture

See [`architecture.md`](architecture.md) for details.

- **`README.md`** — GitHub profile (this repo is the `hieudoanm` profile
  repo content).
- **`crates/`** — Cargo workspace: `harness` (MCP client + agent loop;
  `hieudoanm-tools` serves toolbox commands under `src/tools/`).
- **`scripts/shell/`** — standalone Bash utilities, self-contained and
  executable.
- **`assets/`** — branding SVG/PNG + `svg-to-png.sh`.
- **`notes/`** — design rules (`ai-unslop-design.md`).
- **`docs/`** — this specification set.
- **`Makefile`** — `crates-build`, `harness-build`, `harness-run`, `push`.
