# AGENTS.md — assets

Rules for working in `assets/`.

## Structure

- `branding/svg/*.svg` — canonical sources (`logo.svg`, `og.svg`)
- `branding/png/` — generated output (never edit PNGs directly)
- `svg-to-png.sh` — regeneration script

## Commands

```bash
./assets/svg-to-png.sh     # regenerate branding PNGs (requires rsvg-convert)
```

## Conventions

- SVGs are the sources of truth; PNGs are generated via `rsvg-convert`
  (`brew install librsvg`). Regenerate PNGs in the same commit as SVG edits.
- `branding/` images are used in the GitHub profile README.
- Project card screenshots do **not** live here — they are captured by
  `scripts/query-landing.py --projects` into
  `hieudoanm.github.io/packages/landing/public/projects/`
  (see `README.md`).

## Validation

Regenerated PNGs committed alongside the SVG change.
