# 05 — Data Model

- **Page content** — static HTML files under `page/`; images under
  `page/images/{landing,readme,downloads,releases}/` at 1280×640.
- **Screenshot pipeline** — `snap` produces PNGs from URLs; `snap-apps`
  iterates the README app list; output dirs are the contract.
- **Crate workspace** — `crates/snap`, `crates/harness` (+ shared code);
  binaries built via `cargo build -p <crate>`.
- **Notes** — markdown rules (`ai-unslop-design.md`) applied to
  user-facing pages.
- **security.txt** — `page/.well-known/security.txt` with yearly expiry.
