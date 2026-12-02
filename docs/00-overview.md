# 00 — Overview

Product vision and scope for `hieudoanm`.

- **What it is:** the GitHub profile repo — `README.md` is the profile;
  `page/` is a dependency-free static site deployed to GitHub Pages;
  `crates/` holds Rust tooling (`snap`, `harness`); `scripts/shell/` has
  Bash utilities; `notes/` holds design rules.
- **Why it exists:** one repo for the public profile, its site, and the
  small tools that maintain it.
- **Surfaces:** README, `page/` (plain HTML/CSS/JS, no build), Cargo
  workspace (`snap`, `harness`), shell scripts, assets.
- **Scope boundary:** `page/` must stay dependency-free — no frameworks,
  no JS build, relative paths only (works over `file://` and Pages);
  Firefox-only screenshot tooling (never Chromium).
