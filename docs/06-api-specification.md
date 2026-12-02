# 06 — API Specification

## Makefile contract

```bash
make crates-build     # cargo build --workspace
make harness-build    # cargo build --release -p harness
make harness-run      # cargo run -p harness -- <args>
```

## Crates

- `harness` — MCP client + LLM agent loop; `hieudoanm-tools` toolbox
  commands under `src/tools/`.

## Site scripts (hieudoanm.github.io)

Screenshot/data tooling lives next to the landing app, not in this repo:

```bash
cd hieudoanm.github.io/packages/landing
python3 scripts/query-landing.py <url> -o shot.png   # Firefox screenshot
python3 scripts/query-landing.py --projects          # portfolio captures
python3 scripts/query-downloads.py                   # release assets -> downloads.json
```
