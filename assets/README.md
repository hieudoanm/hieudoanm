# assets

Static assets for the profile README and the `page/` landing site.

## Contents

| Path                                               | Purpose                                                        |
| -------------------------------------------------- | -------------------------------------------------------------- |
| [`branding/`](branding/)                           | Images and vectors used in the GitHub profile README           |
| `branding/svg/`                                    | Source SVGs (`logo.svg`, `og.svg` for the OpenGraph card)      |
| `branding/images/`                                 | Raster exports (`logo.png`, `og.png`)                          |
| [`branding/svg-to-png.sh`](branding/svg-to-png.sh) | Converts every SVG under a directory to PNG via `rsvg-convert` |

## Regenerating branding PNGs

```sh
brew install librsvg   # provides rsvg-convert
./assets/branding/svg-to-png.sh assets/branding
```

## App screenshots

Project card screenshots live in
[`hieudoanm.github.io/packages/landing/public/projects/`](https://github.com/hieudoanm/hieudoanm.github.io/tree/master/packages/landing/public/projects)
and are captured with the [`snap`](../crates/snap/README.md) tool:

```sh
make snap SNAP_ARGS="https://hieudoanm.github.io/<app>/ -o <landing-repo>/packages/landing/public/projects/<app>.png"
```
