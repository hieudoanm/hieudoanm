# 09 — Testing Strategy

- **Rust** — `cargo build -p snap` / `-p harness`; `cargo test` where
  tests exist.
- **Page** — manual/browser check: opens over `file://` and Pages;
  relative paths verified.
- **Screenshots** — regenerated via `make snap-*`; visual review of the
  PNGs is the acceptance check.
- **Shell scripts** — run standalone; keep them self-contained.
- **Acceptance:** `cargo build` clean for crates; `page/` loads without
  console errors.
