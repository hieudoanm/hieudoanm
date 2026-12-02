push:
	git add -A
	git commit --amend --no-edit
	git push -f

# Build all crates in the workspace
crates-build:
	cargo build --workspace

# Build the agent harness in release mode
harness-build:
	cargo build --release -p harness

# Run the harness (needs LLM_* env and an MCP config; see crates/harness/README.md)
# Usage: make harness-run HARNESS_ARGS="--config mcp.json tui"
harness-run:
	cargo run -p harness -- $(HARNESS_ARGS)
