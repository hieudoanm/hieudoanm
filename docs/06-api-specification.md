# 06 — API Specification

## Makefile contract

```bash
make snap SNAP_ARGS="https://example.com -o shot.png"
make snap-apps          # README apps → page/images/landing/
make snap-readmes       # README READMEs → page/images/readme/
make snap-downloads     # app /downloads/ pages → page/images/downloads/
make snap-releases      # GitHub Releases pages → page/images/releases/
make snap-build         # cargo build --release
```

## Crates

- `snap` — screenshot capture CLI (URL → PNG via geckodriver/Firefox).
- `harness` — MCP client + LLM agent loop; `hieudoanm-tools` toolbox
  commands under `src/tools/`.

## Page

Static files only — no API; `page/scripts.js` is the only JS (vanilla).
