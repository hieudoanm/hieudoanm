# AGENTS.md — crates/harness (`harness`)

MCP client + LLM agent loop toolbox. `hieudoanm-tools` also serves the
toolbox commands under `src/tools/`. Modules: `agent`, `config`, `eval`,
`llm`, `mcp`, `permissions`, `serve`, `tui`; binaries under `src/bin/`.

## Commands

```bash
cargo build -p harness
cargo test -p harness
cargo clippy -p harness --all-targets -- -D warnings
```

## Conventions

- Agent loop must surface loading/error states for every async step.
- Tool permissions go through `permissions.rs` — never bypass the gate.
- Keep LLM provider specifics inside `llm.rs`; tools stay provider-agnostic.

## Validation

`cargo test -p harness` + workspace clippy/fmt clean.
