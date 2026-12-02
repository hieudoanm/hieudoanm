# 01 — Requirements

## Functional requirements

- **FR-1** `README.md` renders as the GitHub profile with project links.
- **FR-2** `page/` serves a static site on GitHub Pages — plain
  HTML/CSS, optional vanilla `page/scripts.js`, relative paths only.
- **FR-3** `make snap` / `snap-apps` / `snap-readmes` / `snap-downloads` /
  `snap-releases` capture 1280×640 screenshots via Firefox + geckodriver
  into `page/images/`.
- **FR-4** `crates/snap` — screenshot CLI; `crates/harness` — MCP client +
  LLM agent loop plus `hieudoanm-tools` toolbox commands.
- **FR-5** `scripts/shell/` — standalone executable Bash utilities.
- **FR-6** Branding PNGs regenerable via `assets/branding/svg-to-png.sh`.

## Non-functional requirements

- **NFR-1** `page/` dependency-free: no frameworks, no build step, works
  over `file://`.
- **NFR-2** Firefox only for screenshots — never add Chromium tooling.
- **NFR-3** Screenshots are 1280×640 (2:1); `security.txt` expiry bumped
  yearly.
- **NFR-4** `cargo build -p snap|harness` clean.
