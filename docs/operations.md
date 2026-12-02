# Operations — hieudoanm

## Screenshot workflow

```bash
make snap SNAP_ARGS="https://example.com -o shot.png"   # one-off
make snap-apps        # all README apps → page/images/landing/
make snap-readmes     # README READMEs → page/images/readme/
make snap-downloads   # /downloads/ pages → page/images/downloads/
make snap-releases    # GitHub Releases pages → page/images/releases/
make snap-build       # cargo build --release
```

Prereqs: Firefox (Developer Edition via `FIREFOX_BINARY`), geckodriver on
PATH (auto-started by the targets).

## Rust crates

```bash
cargo build -p snap
cargo build -p harness
cargo test            # workspace tests where present
```

## Assets

```bash
./assets/branding/svg-to-png.sh assets/branding   # needs librsvg
```

## Page checks

- Open `page/index.html` via `file://` — must work (relative paths only).
- Verify `page/.well-known/security.txt` expiry yearly.
- Follow `notes/ai-unslop-design.md` for any user-facing change.
