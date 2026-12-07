#!/usr/bin/env bash
# Build both workbooks as OpenDocument spreadsheets (.ods); they end in the repository's target/spreadsheet/ folder.
# Needs: python3 with openpyxl, and LibreOffice (soffice) on the PATH.
# The two workbooks and the app data are built at the same time, then LibreOffice converts both workbooks at the same time
# (each LibreOffice needs its own user profile to run alongside the other).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$(dirname "$HERE")/target/spreadsheet"
mkdir -p "$OUT"
PY="${PYTHON:-python3}"
export TMPDIR="${SR6_TMPDIR:-$HOME/.cache/sr6-tmp}"; mkdir -p "$TMPDIR"          # temp files on disk, not the small RAM /tmp
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
BLANK="$TMP/Shadowrun 6E - Character Builder.xlsx"
EXAMPLE="$TMP/Shadowrun 6E - Character Builder (Example).xlsx"
"$PY" "$HERE/build.py" "$BLANK" & p1=$!
"$PY" "$HERE/build.py" "$EXAMPLE" example & p2=$!
# same data for the apps (../shared/sr6data.json)
"$PY" "$HERE/export_data.py" & p3=$!
wait $p1; wait $p2; wait $p3
# LibreOffice opens each file, calculates every formula, and saves it as .ods
soffice -env:UserInstallation="file://$TMP/lo1" --headless --calc --convert-to ods --outdir "$OUT" "$BLANK" >/dev/null & c1=$!
soffice -env:UserInstallation="file://$TMP/lo2" --headless --calc --convert-to ods --outdir "$OUT" "$EXAMPLE" >/dev/null & c2=$!
wait $c1; wait $c2
ls -l "$OUT"/*.ods
