# AGENTS.md — assets

Rules for working in `assets/`.

## Structure

- `branding/svg/*.svg` — canonical sources (`logo.svg`, `og.svg`)
- `branding/png/` — generated output (never edit PNGs directly)
- `svg-to-png.sh`, `sync-assets.sh` — regeneration scripts

## Commands

```bash
./assets/svg-to-png.sh     # regenerate branding PNGs (requires rsvg-convert)
./assets/sync-assets.sh    # render branding into page/ (og.png, favicons)
```

## Conventions

- SVGs are the sources of truth; PNGs are generated via `rsvg-convert`
  (`brew install librsvg`). Regenerate PNGs in the same commit as SVG edits.
- `branding/` images are used in the GitHub profile README; `sync-assets.sh`
  renders `og.png`, `favicon-32.png`, `apple-touch-icon.png`, and
  `favicon.ico` into `page/` (`page/favicon.svg` is a separate cropped mark —
  not synced).
- Project card screenshots do **not** live here — they are captured by the
  `snap` tool into `hieudoanm.github.io/packages/landing/public/projects/`
  (see `README.md` and `crates/snap/README.md`).

## Validation

Regenerated PNGs committed alongside the SVG change; `page/` imagery in
sync after `sync-assets.sh`.
