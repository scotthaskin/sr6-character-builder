#!/usr/bin/env bash
# Publishes the web app (web/dist-web, built by build_web.sh) to GitHub Pages: the gh-pages branch of origin, which
# Pages serves at https://scotthaskin.github.io/sr6-character-builder/. Only the built static files go there.
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"          # apps/rust
"$HERE/web/build_web.sh"
REMOTE="$(git -C "$HERE" remote get-url origin)"
TMP="$(mktemp -d)"
cp -r "$HERE/web/dist-web/." "$TMP/"
touch "$TMP/.nojekyll"          # serve the files as they are
cd "$TMP"
git init -q -b gh-pages
git add -A
git -c user.name="$(git -C "$HERE" config user.name)" -c user.email="$(git -C "$HERE" config user.email)" commit -q -m "Web app $(sed -n 's/^version = "\([0-9.]*\)"/\1/p' "$HERE/Cargo.toml" | head -1)"
git push -q -f "$REMOTE" gh-pages
rm -rf "$TMP"
echo "Published to the gh-pages branch"
