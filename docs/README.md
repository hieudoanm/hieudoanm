# hieudoanm — Product Specification

Product strategy · Functional requirements · Architecture · Data model ·
Delivery roadmap

> This document is the product-strategy source. The normative implementation set
> is [`00`–`12`](#normative-documents). Where this document and the numbered
> documents disagree on implementation detail, the numbered documents govern.

## Normative documents

| #   | Document                                                 | Governs                                                      |
| --- | -------------------------------------------------------- | ------------------------------------------------------------ |
| 00  | [`00-overview.md`](00-overview.md)                       | Product vision and scope                                     |
| 01  | [`01-requirements.md`](01-requirements.md)               | Functional/non-functional requirements                       |
| 02  | [`02-features.md`](02-features.md)                       | User-visible behaviour                                       |
| 03  | [`03-user-stories.md`](03-user-stories.md)               | User goals and acceptance scenarios                          |
| 04  | [`04-architecture.md`](04-architecture.md)               | Repo layout, crate boundaries                                |
| 05  | [`05-data-model.md`](05-data-model.md)                   | Content/assets model                                         |
| 06  | [`06-api-specification.md`](06-api-specification.md)     | CLI surfaces, Makefile contract                              |
| 07  | [`07-ui-ux-design.md`](07-ui-ux-design.md)               | Design rules for user-facing surfaces                        |
| 08  | [`08-tech-stack.md`](08-tech-stack.md)                   | Allowed technologies and dependency policy                   |
| 09  | [`09-testing-strategy.md`](09-testing-strategy.md)       | Test layers, fixtures, acceptance criteria                   |
| 10  | [`10-implementation-plan.md`](10-implementation-plan.md) | Phased delivery plan                                         |
| 11  | [`11-deployment.md`](11-deployment.md)                   | CI, GitHub Pages                                              |
| 12  | [`12-operations.md`](12-operations.md)                   | Operations: monitoring, security, rollback                   |

---

## 1. Product vision

The `hieudoanm` GitHub profile repository: a README profile plus the assets,
notes, shell utilities, and Rust tooling that maintain it. The personal site
(resume, projects, downloads) lives in the sibling repo
`hieudoanm.github.io` (`packages/landing` → GitHub Pages).

## 2. Target users

| Persona    | Primary need                  | Desired outcome                    |
| ---------- | ----------------------------- | ---------------------------------- |
| Visitor    | See projects + profile        | README + `hieudoanm.github.io` site |
| Maintainer | Regenerate branding/screenshots | `svg-to-png.sh`, `query-landing.py` |
| Agent      | Run LLM tooling               | `harness` crate (now in `omni`)   |

## 3. Scope and priorities

- **P0** — Profile README rendered by GitHub.
- **P1** — `packages/landing` linktree, `scripts/shell/` utilities,
  `notes/` rules, `assets/` branding pipeline.

## 4. Functional requirements

See [`01-requirements.md`](01-requirements.md).

## 5. User journeys

### Journey A — View the profile

1. Visit `github.com/hieudoanm` → README renders.
2. Visit `hieudoanm.github.io` → resume at `/`, projects at `/projects`,
   downloads at `/downloads` (all in `hieudoanm.github.io/packages/landing`).

### Journey B — Regenerate assets

1. `./assets/svg-to-png.sh` → branding PNGs (needs `rsvg-convert`).
2. `python3 scripts/query-landing.py --projects` in `hieudoanm.github.io`
   → project card screenshots.
3. `python3 scripts/query-downloads.py` in `hieudoanm.github.io` →
   `downloads.json` for the `/downloads` page.

## 6. Application surface

| Surface          | Purpose                                        |
| ---------------- | ---------------------------------------------- |
| `README.md`      | GitHub profile README (the repo IS the profile)|
| `scripts/shell/` | Standalone Bash utilities                      |
| `packages/landing` | Next.js linktree → GitHub Pages             |
| `notes/`         | Design rules (e.g. `ai-unslop-design.md`)      |
| `assets/`        | Branding + `svg-to-png.sh`                     |
| `docs/`          | This specification set                         |

## 7. Technical architecture

See [`04-architecture.md`](04-architecture.md) and [`architecture.md`](architecture.md).

## 8. Current implementation status

Profile live; personal site deployed from `hieudoanm.github.io`; the
linktree deploys from `packages/landing` via GitHub Pages; CI runs landing
checks on `master`. The `harness` crate moved to the `omni` repo.

## 9. Non-functional requirements

See [`01-requirements.md`](01-requirements.md).

## 10. Design and UX

See [`07-ui-ux-design.md`](07-ui-ux-design.md).

## 11. Testing strategy

See [`09-testing-strategy.md`](09-testing-strategy.md).

## 12. Deployment

See [`11-deployment.md`](11-deployment.md) and [`12-operations.md`](12-operations.md).

## 13. Contributing

See [`AGENTS.md`](../AGENTS.md).

## 14. License

See [LICENSE](../LICENSE).
