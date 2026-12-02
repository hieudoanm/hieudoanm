# 11 — Deployment

- **Profile/README** — rendered by GitHub directly; no deploy step.
- **Page** — `page/` deploys to GitHub Pages (repo is the profile repo;
  Pages serves the directory per repo settings).
- **Crates** — local builds via `cargo build -p <crate>`; no published
  binaries required.
- **Assets** — regenerate PNGs with `./assets/branding/svg-to-png.sh
  assets/branding` (needs `brew install librsvg`).
