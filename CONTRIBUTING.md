# Contributing to hieudoanm

Thanks for contributing to the `hieudoanm` profile repository.

## Scope

- `README.md` — GitHub profile README.
- `assets/` — static assets; `branding/` holds README images/SVGs and
  `svg-to-png.sh`.
- `scripts/shell/` — standalone Bash utilities.
- `crates/harness/` — MCP client + LLM agent loop (`hieudoanm-tools`).
- `notes/` — design rules and notes.
- `docs/` — product specification set.

The personal site lives in `hieudoanm.github.io` (`packages/landing`) —
changes to it belong there, not in this repo.

## Rules

- Follow `notes/ai-unslop-design.md` for anything user-facing.
- External links use `target="_blank" rel="noopener noreferrer"`.

## Checks

```bash
# shell scripts
bash -n scripts/shell/*.sh

# rust workspace
cargo fmt --all -- --check && cargo clippy --workspace && cargo test --workspace
```

## Pull requests

- Small, focused changes.

## License

By contributing, you agree that your contributions will be licensed under the
repository license in [`LICENSE`](LICENSE).
