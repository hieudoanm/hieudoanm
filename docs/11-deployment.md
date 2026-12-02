# 11 — Deployment

- **Profile/README** — rendered by GitHub directly; no deploy step.
- **Site** — deployed from `hieudoanm.github.io` (`packages/landing`
  static export → GitHub Pages at `https://hieudoanm.github.io/`).
- **Crates** — local builds via `cargo build -p <crate>`; no published
  binaries required.
- **Assets** — regenerate PNGs with `./assets/svg-to-png.sh`
  (needs `brew install librsvg`).
- **CI** — `.github/workflows/ci.yaml` runs the Rust quality gate on
  `master`; no Pages deploy from this repo.
