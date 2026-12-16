# 06 — API Specification

## Makefile contract

```bash
make push    # git add -A + amend + force-push
```

## Crates (in `omni`)

- `omni-cli` — the shipped `omni` CLI.
- `harness` — MCP client + LLM agent loop; `hieudoanm-tools` toolbox
  commands under `src/tools/`. Build/test via `cargo` in `omni`.

## Site scripts (hieudoanm.github.io)

Screenshot/data tooling lives next to the landing app, not in this repo:

```bash
cd hieudoanm.github.io/packages/landing
python3 scripts/query-landing.py <url> -o shot.png   # Firefox screenshot
python3 scripts/query-landing.py --projects          # portfolio captures
python3 scripts/query-downloads.py                   # release assets -> downloads.json
```
