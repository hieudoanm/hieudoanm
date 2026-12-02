# 04 — Architecture

See [`architecture.md`](architecture.md) for details.

- **`README.md`** — GitHub profile (this repo is the `hieudoanm` profile
  repo content).
- **`page/`** — static site: plain HTML/CSS + optional vanilla
  `scripts.js`; no frameworks, no build, relative paths only.
- **`crates/`** — Cargo workspace: `snap` (geckodriver screenshots) and
  `harness` (MCP client + agent loop; `hieudoanm-tools` serves toolbox
  commands under `src/tools/`).
- **`scripts/shell/`** — standalone Bash utilities, self-contained and
  executable.
- **`assets/`** — branding SVG/PNG + `svg-to-png.sh`.
- **`notes/`** — design rules consumed by `page/` work.
- **`Makefile`** — `snap-*` targets orchestrating Firefox + geckodriver
  (auto-starts geckodriver; `FIREFOX_BINARY` selects the binary).
