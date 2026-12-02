# 12 — Operations

See [`operations.md`](operations.md) for the runbook.

- **Screenshot freshness:** `page/images/` drifts as apps change —
  rerun the relevant `make snap-*` target after app updates.
- **Firefox only:** never add Chromium/Chrome screenshot tooling; select
  the binary via `FIREFOX_BINARY`.
- **geckodriver:** `snap`/`snap-*` auto-start it if needed — ensure it's
  on PATH or installed.
- **security.txt:** bump `page/.well-known/security.txt` expiry yearly.
- **Design rules:** `page/` changes must follow
  `notes/ai-unslop-design.md`.
- **Rollback:** Pages redeploys from `master`; images are regenerated
  artifacts — revert + rerun snap targets.
