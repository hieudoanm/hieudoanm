# assets

Static assets for the profile README and the `page/` landing site.

## Contents

| Path                                | Purpose                                                          |
| ----------------------------------- | ---------------------------------------------------------------- |
| [`branding/`](branding/)            | Images and vectors used in the GitHub profile README and `page/` |
| `branding/svg/`                     | Source SVGs (`logo.svg`, `og.svg` for the OpenGraph card)        |
| `branding/png/`                     | Raster exports (`logo.png`, `og.png`) — generated, do not edit  |
| [`svg-to-png.sh`](svg-to-png.sh)    | Converts every `assets/**/svg/*.svg` to a sibling PNG            |
| [`sync-assets.sh`](sync-assets.sh)  | Renders branding into `page/` (`og.png`, favicons, touch icon)   |

## Regenerating branding PNGs

```sh
brew install librsvg   # provides rsvg-convert
./assets/svg-to-png.sh
```

## Syncing into `page/`

```sh
./assets/sync-assets.sh   # og.png + favicon-32.png + apple-touch-icon.png + favicon.ico
```

(`sync-assets.sh` also needs ImageMagick for `favicon.ico` — `brew install imagemagick`.)

## App screenshots

Project card screenshots live in
[`hieudoanm.github.io/packages/landing/public/projects/`](https://github.com/hieudoanm/hieudoanm.github.io/tree/master/packages/landing/public/projects)
and are captured with the [`snap`](../crates/snap/README.md) tool:

```sh
make snap SNAP_ARGS="https://hieudoanm.github.io/<app>/ -o <landing-repo>/packages/landing/public/projects/<app>.png"
```
