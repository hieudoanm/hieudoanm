# 00 — Overview

Product vision and scope for `hieudoanm`.

- **What it is:** the GitHub profile repo — `README.md` is the profile;
  `scripts/shell/` has Bash utilities; `notes/` holds design rules;
  `assets/` holds branding.
- **Why it exists:** one repo for the public profile and the small tools
  that maintain it. The personal site lives in `hieudoanm.github.io`.
- **Surfaces:** README, shell scripts, assets, docs. Rust tooling
  (`harness`) lives in `omni/crates/harness`.
- **Scope boundary:** this repo hosts no website — `hieudoanm.github.io`
  (`packages/landing`) owns `https://hieudoanm.github.io/`.
