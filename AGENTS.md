# AGENTS.md

Conventions and commands for working in this repository.

## Structure

- `README.md` — GitHub profile README (the repo is the `hieudoanm` profile repo content)
- `assets/` — static assets; `branding/` holds README images and SVGs;
  `svg-to-png.sh` regenerates PNGs
- `scripts/shell/` — standalone Bash utilities (self-contained, executable)
- `notes/` — design rules and other notes (`ai-unslop-design.md`)

The personal site lives in the sibling repo `hieudoanm.github.io`
(`packages/landing`, deployed to `https://hieudoanm.github.io/`). The agent
harness (`hieudoanm` / `hieudoanm-tools` binaries) lives in `omni/crates/harness`.

## Commands

```sh
make push    # git add -A + amend + force-push (personal workflow helper)
```

Regenerate branding PNGs: `./assets/svg-to-png.sh` (requires
`brew install librsvg`).

## Conventions

- Follow `notes/ai-unslop-design.md` for anything user-facing.
- External links use `target="_blank" rel="noopener noreferrer"`.

## Validation

Shell scripts: `bash -n scripts/shell/*.sh`. This repo has no Rust code —
the harness crate moved to `omni` (`cargo` checks run there).
