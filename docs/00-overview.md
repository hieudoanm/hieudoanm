# 00 — Overview

Product vision and scope for `hieudoanm`.

- **What it is:** the GitHub profile repo — `README.md` is the profile;
  `crates/` holds Rust tooling (`harness`); `scripts/shell/` has Bash
  utilities; `notes/` holds design rules; `assets/` holds branding.
- **Why it exists:** one repo for the public profile and the small tools
  that maintain it. The personal site lives in `hieudoanm.github.io`.
- **Surfaces:** README, Cargo workspace (`harness`), shell scripts,
  assets, docs.
- **Scope boundary:** this repo hosts no website — `hieudoanm.github.io`
  (`packages/landing`) owns `https://hieudoanm.github.io/`.
