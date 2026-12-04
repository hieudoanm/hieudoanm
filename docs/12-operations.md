# 12 — Operations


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

---

## Asset workflow

```bash
./assets/svg-to-png.sh   # branding SVG → PNG (needs librsvg)
```

Commit regenerated PNGs in the same change as the SVG edit.

## Site assets (hieudoanm.github.io)

```bash
cd ../hieudoanm.github.io/packages/landing
python3 scripts/query-landing.py --projects    # portfolio screenshots
python3 scripts/query-downloads.py             # release assets → downloads.json
```

Prereqs: Firefox (Developer Edition via `FIREFOX_BINARY`), geckodriver on
PATH (auto-started).

## Rust crates

None in this repo — `harness`/`omni-cli` live in `omni/crates/`; run
`cargo build -p harness` / `cargo test` there.

## Checks

- README links resolve (`hieudoanm.github.io`, LinkedIn, etc.).
- Bump `.well-known/security.txt` expiry yearly — served by
  `hieudoanm.github.io`.
- Follow `notes/ai-unslop-design.md` for any user-facing change.
