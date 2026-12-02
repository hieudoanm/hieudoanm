#!/usr/bin/env bash
# Sync canonical branding SVGs into page/.
#
#   assets/branding/svg/og.svg   -> page/og.png (1280x640)
#   assets/branding/svg/logo.svg -> page/favicon-32.png, apple-touch-icon.png,
#                                   favicon.ico (16/32/48/256)
#
# page/favicon.svg is a separate cropped mark — not synced.
# Requires rsvg-convert (librsvg); ImageMagick (magick) for favicon.ico.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BRANDING_SVG="$REPO_ROOT/assets/branding/svg"
PAGE_DIR="$REPO_ROOT/page"

command -v rsvg-convert >/dev/null 2>&1 || {
  echo "rsvg-convert is required but not installed" >&2
  echo "  macOS:  brew install librsvg" >&2
  exit 1
}

if [ -f "$BRANDING_SVG/og.svg" ]; then
  rsvg-convert -o "$PAGE_DIR/og.png" "$BRANDING_SVG/og.svg"
  echo "rendered $BRANDING_SVG/og.svg -> $PAGE_DIR/og.png"
fi

if [ -f "$BRANDING_SVG/logo.svg" ]; then
  rsvg-convert -w 32 -h 32 -o "$PAGE_DIR/favicon-32.png" "$BRANDING_SVG/logo.svg"
  rsvg-convert -w 180 -h 180 -o "$PAGE_DIR/apple-touch-icon.png" "$BRANDING_SVG/logo.svg"
  echo "rendered favicon-32.png + apple-touch-icon.png"

  if command -v magick >/dev/null 2>&1; then
    magick -background none "$BRANDING_SVG/logo.svg" \
      \( -clone 0 -resize 16x16 \) \
      \( -clone 0 -resize 32x32 \) \
      \( -clone 0 -resize 48x48 \) \
      \( -clone 0 -resize 256x256 \) \
      -delete 0 "$PAGE_DIR/favicon.ico"
    echo "rendered $PAGE_DIR/favicon.ico (16/32/48/256)"
  else
    echo "note: 'magick' not found — favicon.ico left unchanged" >&2
  fi
fi
