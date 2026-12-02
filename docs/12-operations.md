# 12 — Operations

See [`operations.md`](operations.md) for the runbook.

- **Branding freshness:** rerun `./assets/svg-to-png.sh` after SVG edits
  and commit the PNGs in the same change.
- **Site screenshots/data:** `query-landing.py` / `query-downloads.py`
  live in `hieudoanm.github.io/packages/landing/scripts/` — run them
  there after app updates.
- **security.txt:** the site serves `.well-known/security.txt` from
  `hieudoanm.github.io` — bump its expiry yearly there.
- **Design rules:** user-facing changes must follow
  `notes/ai-unslop-design.md`.
- **Rollback:** README/assets changes revert via git; the site deploys
  from `hieudoanm.github.io` master.
