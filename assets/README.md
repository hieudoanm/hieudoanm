# assets

Static assets for the GitHub profile README.

## Contents

| Path                               | Purpose                                                   |
| ---------------------------------- | --------------------------------------------------------- |
| [`branding/`](branding/)           | Images and vectors used in the GitHub profile README      |
| `branding/svg/`                    | Source SVGs (`logo.svg`, `og.svg` for the OpenGraph card) |
| `branding/png/`                    | Raster exports (`logo.png`, `og.png`) — generated, do not edit |
| [`svg-to-png.sh`](svg-to-png.sh)   | Converts every `assets/**/svg/*.svg` to a sibling PNG     |

## Regenerating branding PNGs

```sh
brew install librsvg   # provides rsvg-convert
./assets/svg-to-png.sh
```

## App screenshots

Project card screenshots live in
[`hieudoanm.github.io/packages/landing/public/projects/`](https://github.com/hieudoanm/hieudoanm.github.io/tree/master/packages/landing/public/projects)
and are captured with `query-landing.py` in the `hieudoanm.github.io` repo:

```sh
cd ../hieudoanm.github.io/packages/landing
python3 scripts/query-landing.py --projects
```
