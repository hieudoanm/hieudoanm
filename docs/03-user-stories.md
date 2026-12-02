# 03 — User Stories

- **As a visitor**, I want the profile README and `page/` site to show my
  projects with real screenshots. *Acceptance:* README links resolve;
  `page/images/` contains current 1280×640 captures.
- **As the maintainer**, I want `make snap-readmes` / `snap-downloads` /
  `snap-releases` to refresh the bulk screenshot sets so `page/images/`
  stays current. *Acceptance:* images regenerate into the right
  `page/images/` subdirs.
- **As an agent**, I want `harness` to drive MCP tools and LLM loops for
  repo tasks. *Acceptance:* `cargo build -p harness` + toolbox commands run.
- **As a designer**, I want `notes/ai-unslop-design.md` to govern
  user-facing pages. *Acceptance:* `page/` follows it.
