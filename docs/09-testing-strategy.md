# 09 — Testing Strategy

- **Rust** — `cargo build -p harness`; `cargo test` where tests exist.
- **CI** — `.github/workflows/ci.yaml` runs `cargo fmt --check`,
  `cargo clippy -D warnings`, `cargo test` on push/PR to `master`.
- **Shell scripts** — run standalone; keep them self-contained.
- **Site** — verified in `hieudoanm.github.io` (`tsc`, `lint`, `build`,
  Playwright e2e for `/`).
- **Acceptance:** `cargo build` clean for crates; README links resolve.
