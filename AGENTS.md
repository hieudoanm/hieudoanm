# AGENTS.md

Conventions and commands for working in this repository.

## Structure

- `README.md` — GitHub profile README (the repo is the `hieudoanm` profile repo content)
- `page/` — static landing page (plain HTML/CSS, no build step); deployed to GitHub Pages
- `assets/` — static assets; `branding/` holds README/`page/` images and SVGs;
  `svg-to-png.sh` regenerates PNGs, `sync-assets.sh` renders them into `page/`
- `scripts/shell/` — standalone Bash utilities (self-contained, executable)
- `crates/` — Cargo workspace: `snap` (Firefox screenshots) and `harness`
  (MCP client + LLM agent loop; `hieudoanm-tools` also serves the toolbox
  commands under `src/tools/`)
- `notes/` — design rules and other notes (`ai-unslop-design.md` applies to `page/`)

## Commands

```sh
make snap SNAP_ARGS="https://example.com -o shot.png"   # one screenshot
make snap-readmes                                     # all README READMEs -> page/images/readme/
make snap-downloads                                   # all app /downloads/ pages -> page/images/downloads/
make snap-releases                                    # all GitHub Releases pages -> page/images/releases/
make snap-build                                       # cargo build --release
```

`snap`/`snap-readmes`/`snap-downloads`/`snap-releases` auto-start `geckodriver` if needed. Firefox is selected
via `FIREFOX_BINARY` (Firefox Developer Edition is installed at
`/Applications/Firefox Developer Edition.app`).

Regenerate branding PNGs: `./assets/svg-to-png.sh` (requires
`brew install librsvg`); render them into `page/`: `./assets/sync-assets.sh`
(ImageMagick needed for `favicon.ico`).

Rust crates live in the `crates/` Cargo workspace — build with
`cargo build -p snap` / `cargo build -p harness` from the repo root.

## Conventions

- `page/` must stay dependency-free: no frameworks, no JS build, relative
  paths only (must work over `file://` and GitHub Pages). A small vanilla
  script is allowed — see `page/scripts.js`.
- Screenshots are 1280×640 (2:1); keep `images/` files at that size.
- Never add Chromium/Chrome-based screenshot tooling — Firefox only.
- Follow `notes/ai-unslop-design.md` for anything user-facing.
- `security.txt` expiry (`page/.well-known/security.txt`) must be bumped
  yearly.

## Validation

Serve `page/` (`python3 -m http.server 8000` from repo root) and click through
both views and the accordions; `cargo build -p snap` / `-p harness` for crate
changes.
