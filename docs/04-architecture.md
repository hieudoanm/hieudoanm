# 04 — Architecture


- **`README.md`** — GitHub profile (this repo is the `hieudoanm` profile
  repo content).
- **`scripts/shell/`** — standalone Bash utilities, self-contained and
  executable.
- **`assets/`** — branding SVG/PNG + `svg-to-png.sh`.
- **`notes/`** — design rules (`ai-unslop-design.md`).
- **`docs/`** — this specification set.
- **`Makefile`** — `push`.

---

## Layout

```
hieudoanm/
├── README.md            # GitHub profile (repo = profile content)
├── scripts/shell/       # standalone Bash utilities
├── assets/              # branding svg/png + svg-to-png.sh
├── notes/               # design rules (ai-unslop-design.md)
├── docs/                # this specification set
└── Makefile             # push
```

The personal site (`/` resume, `/projects`, `/downloads`) is maintained in
the sibling repo `hieudoanm.github.io/packages/landing` and deployed to
`https://hieudoanm.github.io/` — this repo intentionally hosts no website.

## Screenshot/data pipeline (in hieudoanm.github.io)

```
URLs / GitHub releases API
   │ python3 scripts/query-landing.py|query-downloads.py
   ▼
packages/landing/public/projects/*.png  (1280x640)
packages/landing/src/components/routes/downloads/downloads.json
```

`query-landing.py` auto-starts geckodriver; `FIREFOX_BINARY` picks the
Firefox build (Developer Edition installed at
`/Applications/Firefox Developer Edition.app`).

## Key decisions

- **Profile repo without a site:** the repo is the GitHub profile;
  `hieudoanm.github.io` owns the domain, so `page/` was removed rather
  than duplicated.
- **No Rust here:** `harness` moved to `omni/crates/harness` (workspace
  with `omni-cli`); `scripts/shell/` stays dependency-free.
- **Notes as rules:** `notes/ai-unslop-design.md` is the design contract
  for user-facing surfaces.
