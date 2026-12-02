# 05 — Data Model

- **Page content** — static HTML files under `page/`; images under
  `page/images/{readme,downloads,releases}/` at 1280×640.
- **Screenshot pipeline** — `snap` produces PNGs from URLs; the bulk
  modes iterate the `APPS` list; output dirs are the contract. Project
  card screenshots live in `hieudoanm.github.io/packages/landing/public/projects/`.
- **Crate workspace** — `crates/snap`, `crates/harness` (+ shared code);
  binaries built via `cargo build -p <crate>`.
- **Notes** — markdown rules (`ai-unslop-design.md`) applied to
  user-facing pages.
- **security.txt** — `page/.well-known/security.txt` with yearly expiry.
