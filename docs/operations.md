# Operations — hieudoanm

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
