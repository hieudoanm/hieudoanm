# 09 — Testing Strategy

- **Rust** — none in this repo; `cargo` checks run in `omni`.
- **CI** — minimal; heavy checks live in the sibling repos.
- **Shell scripts** — run standalone; keep them self-contained.
- **Site** — verified in `hieudoanm.github.io` (`tsc`, `lint`, `build`,
  Playwright e2e for `/`).
- **Acceptance:** README links resolve; `bash -n` clean on shell scripts.
