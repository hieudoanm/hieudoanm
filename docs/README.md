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
| 04  | [`04-architecture.md`](04-architecture.md)               | Repo layout, crate boundaries, page pipeline                 |
| 05  | [`05-data-model.md`](05-data-model.md)                   | Content/assets model, screenshot specs                       |
| 06  | [`06-api-specification.md`](06-api-specification.md)     | CLI surfaces (snap, harness), Makefile contract              |
| 07  | [`07-ui-ux-design.md`](07-ui-ux-design.md)               | Profile page design rules                                    |
| 08  | [`08-tech-stack.md`](08-tech-stack.md)                   | Allowed technologies and dependency policy                   |
| 09  | [`09-testing-strategy.md`](09-testing-strategy.md)       | Test layers, fixtures, acceptance criteria                   |
| 10  | [`10-implementation-plan.md`](10-implementation-plan.md) | Phased delivery plan                                         |
| 11  | [`11-deployment.md`](11-deployment.md)                   | CI, GitHub Pages                                              |
| 12  | [`12-operations.md`](12-operations.md)                   | Operations: monitoring, security, rollback                   |

---

## 1. Product vision

The `hieudoanm` GitHub profile repository: a README profile plus a
static `page/` landing deployed to GitHub Pages, Rust tooling crates
(`snap` — Firefox screenshots via geckodriver; `harness` — MCP client +
LLM agent loop), Bash utilities, and curated notes.

## 2. Target users

| Persona   | Primary need                     | Desired outcome                  |
| --------- | -------------------------------- | -------------------------------- |
| Visitor   | See projects + proof screenshots | Profile README + `page/` site    |
| Maintainer| Regenerate screenshots/assets    | `make snap-*` targets            |
| Agent     | Run LLM tooling                  | `harness` crate                  |

## 3. Scope and priorities

- **P0** — Profile README + `page/` static site on GitHub Pages.
- **P1** — `snap`/`harness` crates, `scripts/shell/` utilities, notes.

## 4. Functional requirements

See [`01-requirements.md`](01-requirements.md).

## 5. User journeys

### Journey A — View the profile

1. Visit `github.com/hieudoanm` → README renders.
2. Visit `hieudoanm.github.io` → `page/` site linking to the `/projects`
   catalog (maintained in `hieudoanm.github.io/packages/landing`).

### Journey B — Regenerate screenshots

1. `make snap SNAP_ARGS="<url> -o shot.png"` → one-off Firefox capture;
   `make snap-readmes` / `snap-downloads` / `snap-releases` → bulk captures
   into `page/images/`.

## 6. Application surface

| Surface          | Purpose                                   |
| ---------------- | ----------------------------------------- |
| `README.md`      | GitHub profile README (the repo IS the profile) |
| `page/`          | Dependency-free static site → GitHub Pages|
| `crates/snap`    | Firefox screenshot CLI (geckodriver)      |
| `crates/harness` | MCP client + LLM agent loop; `hieudoanm-tools` toolbox |
| `scripts/shell/` | Standalone Bash utilities                 |
| `notes/`         | Design rules (e.g. `ai-unslop-design.md`)|
| `assets/`        | Branding + `svg-to-png.sh`                |

## 7. Technical architecture

See [`04-architecture.md`](04-architecture.md) and [`architecture.md`](architecture.md).

## 8. Current implementation status

Profile live; `page/` deployed; `snap`/`harness` crates build via cargo;
`make snap-*` targets regenerate screenshot sets.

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
