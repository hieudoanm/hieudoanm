# 01 — Requirements

## Functional requirements

- **FR-1** `README.md` renders as the GitHub profile with project links.
- **FR-2** The agent harness (`hieudoanm` / `hieudoanm-tools`) lives in
  `omni/crates/harness` — MCP client + LLM agent loop + toolbox commands.
- **FR-3** `scripts/shell/` — standalone executable Bash utilities.
- **FR-4** Branding PNGs regenerable via `assets/svg-to-png.sh`.

## Non-functional requirements

- **NFR-1** Shell scripts stay self-contained — no dependencies beyond
  standard tools.
- **NFR-2** Rust checks (`cargo fmt/clippy/test`) run in `omni`, where
  the workspace lives.
- **NFR-3** External links use `target="_blank" rel="noopener noreferrer"`.
