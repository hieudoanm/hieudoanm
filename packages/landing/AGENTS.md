# AGENTS.md — packages/landing

Next.js 16 (App Router) static-export linktree page + Tailwind CSS v4 + DaisyUI
5, deployed to GitHub Pages at `https://hieudoanm.github.io/hieudoanm/` (project
site — `basePath: "/hieudoanm"`, `assetPrefix` likewise in production).

## Commands

```bash
pnpm install
pnpm run dev      # dev server (basePath applies)
pnpm run build    # static export → out/ (uploaded to Pages by CI)
pnpm run lint
pnpm run typecheck
```

## Structure

- `src/app/layout.tsx` — metadata, fonts, theme init script, JSON-LD `Person`,
  floating `ThemeToggle`.
- `src/app/page.tsx` — the linktree: avatar, name/handle, bio, and the link
  cards (LinkedIn, X, Ko-fi, GitHub, Website). Links are a typed `LINKS`
  array — edit it to add/remove entries.
- `src/components/molecules/` — shared components (`Navbar`, `Hero`, `Features`,
  `CTA`, `Footer`, `SectionHead`, `Terminal`, `ThemeToggle`). These files are
  **byte-identical across all `hieudoanm/*/packages/landing` repos** (only the
  theme names in `ThemeToggle` differ per repo) — do not fork them; pass
  content via props instead.
- `src/app/globals.css` — Tailwind v4 imports + the custom DaisyUI `hieudoanm`
  light / `hieudoanm-dark` themes (dark is the default).
- `public/` — `favicon.ico`, `favicon.svg`, `logo.*`, `og.png`/`og.svg`,
  `robots.txt`, `llms.txt`, `humans.txt`, served under `/hieudoanm/` in
  production. `logo.*`/`og.*` are copies of `assets/branding/` in the repo
  root — regenerate there and re-copy when the brand changes.

## Conventions

- Keep `output: "export"` in `next.config.ts` — the site must build to static
  HTML in `out/`; no server features or API routes.
- `basePath`/`assetPrefix` are `/hieudoanm` in production builds; `next/link`
  and metadata get it automatically, raw `<img src>` paths must include it.
- Theme is light/dark via `data-theme="hieudoanm"`/`"hieudoanm-dark"` on
  `<html>`; the init script in `layout.tsx` must stay in sync with
  `ThemeToggle`'s storage key (`hieudoanm-theme`) and theme names.
- Fonts: Inter via `next/font`; mono stack for terminal/code only.
- External links use `target="_blank" rel="noopener noreferrer"`.
- Design follows the "AI unslop" rules: no filler badges, monospace only for
  code/commands.
- Raster assets (`logo.png`, `og.png`, `favicon.ico`) are rendered from the SVG
  sources with `rsvg-convert`/`magick` — regenerate them when the SVGs change.

## Validation

`pnpm run lint` + `pnpm run typecheck` + `pnpm run build` (static export must
produce `out/`).
