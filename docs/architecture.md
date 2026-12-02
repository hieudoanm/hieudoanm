# Architecture — hieudoanm

## Layout

```
hieudoanm/
├── README.md            # GitHub profile (repo = profile content)
├── page/                # dependency-free static site → GitHub Pages
│   ├── index.html …     # plain HTML/CSS
│   ├── scripts.js       # optional vanilla JS
│   ├── images/          # 1280x640 screenshots (landing/readme/downloads/releases)
│   └── .well-known/security.txt
├── crates/
│   ├── snap/            # Firefox screenshot CLI (geckodriver)
│   └── harness/         # MCP client + LLM agent loop; hieudoanm-tools
├── scripts/shell/       # standalone Bash utilities
├── assets/              # branding svg/png + svg-to-png.sh
├── notes/               # design rules (ai-unslop-design.md)
└── Makefile             # snap, snap-apps, snap-readmes, snap-downloads,
                         # snap-releases, snap-build
```

## Screenshot pipeline

```
URLs (README apps / readmes / downloads / releases)
   │ make snap-<set>  →  crates/snap (geckodriver + Firefox)
   ▼
page/images/<set>/*.png  (1280x640)
```

`snap` auto-starts geckodriver; `FIREFOX_BINARY` picks the Firefox build
(Developer Edition installed at `/Applications/Firefox Developer
Edition.app`).

## Key decisions

- **Profile repo as site source:** the repo is the GitHub profile; `page/`
  is deliberately framework-free so it works over `file://` and Pages
  with zero build.
- **Firefox-only captures:** reproducible screenshots without Chromium.
- **Rust for tools, Bash for glue:** `snap`/`harness` are real crates;
  `scripts/shell/` stays dependency-free.
- **Notes as rules:** `notes/ai-unslop-design.md` is the design contract
  for user-facing pages.
