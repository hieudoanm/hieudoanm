# page

Static landing page listing Hieu Doan's projects. Plain HTML and CSS with a
small vanilla `scripts.js` that renders the project lists — no build step, no
frameworks, no dependencies.

## Structure

| Path                                | Purpose                                                   |
| ----------------------------------- | --------------------------------------------------------- |
| `index.html`                        | The page itself                                           |
| `styles.scss`                       | Style source; compiles to `styles.css`                    |
| `styles.css`                        | Generated CSS — do not edit by hand                       |
| `scripts.js`                        | Contribution data (`CONTRIB`) + list renderer          |
| `images/readme/`                    | Full-page GitHub README captures, `<app>.png`             |
| `favicon.*`, `apple-touch-icon.png` | Icons (generated from `assets/branding/svg/logo.svg`)     |
| `og.png`                            | OpenGraph image (rendered from `assets/branding/svg/og.svg` by `assets/sync-assets.sh`) |
| `robots.txt`, `humans.txt`          | Crawler/credit metadata                                   |
| `.well-known/security.txt`          | Security contact (RFC 9116)                               |
| `site.webmanifest`                  | Web app manifest                                          |

## Screenshot pipeline

The page lists only Open Contributions, Mini-Apps, and a link to the project
catalog at `https://hieudoanm.github.io/projects/` (maintained in
`hieudoanm.github.io/packages/landing`, including its card screenshots).

Bulk captures into `page/images/` use the [`snap`](../crates/snap/README.md)
tool:

```sh
make snap-readmes  # captures every app's GitHub README -> page/images/readme/
make snap-downloads  # captures every app's /downloads/ page -> page/images/downloads/
make snap-releases   # captures every app's GitHub Releases page -> page/images/releases/
```

## Design rules

Follow [`notes/ai-unslop-design.md`](../notes/ai-unslop-design.md): real product
screenshots, one accent colour, consistent spacing/radius, no filler badges or
decorative emoji.

## Local preview

```sh
python3 -m http.server 8000   # from the repo root
open http://localhost:8000/page/
```

The page uses relative paths (`styles.css`, `images/…`) so it works over
`file://` and when deployed to GitHub Pages (see
[`.github/workflows/ci.yaml`](../.github/workflows/ci.yaml), which uploads
`page/` as the Pages artifact).
