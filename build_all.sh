#!/usr/bin/env bash
# Build every app in apps/ for every platform it supports: runs apps/<impl>/build_all.sh, which puts its programs in
# target/<impl>/<platform>/. Rebuild the shared data first with builder/make.sh (it writes shared/sr6data.json and
# target/spreadsheet/).
#   ./build_all.sh              every app still developed (not the frozen ones below)
#   ./build_all.sh python-qt    only the named app(s), frozen ones too
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
export TMPDIR="${SR6_TMPDIR:-$HOME/.cache/sr6-tmp}"; mkdir -p "$TMPDIR"          # temp files on disk, not the small RAM /tmp
FROZEN="python-qt cpp-qt"          # no longer developed (Nov 2026): built only when named
if [ $# -gt 0 ]; then IMPLS=("$@"); else
    IMPLS=(); for d in "$HERE"/apps/*/; do n="$(basename "$d")"; case " $FROZEN " in *" $n "*) echo "== $n: frozen, skipped (name it to build it)";; *) IMPLS+=("$n");; esac; done
fi
fail=0
for impl in "${IMPLS[@]}"; do
    script="$HERE/apps/$impl/build_all.sh"
    if [ ! -x "$script" ]; then echo "== $impl: no build_all.sh, skipped"; continue; fi
    echo "== $impl"
    "$script" || { echo "== $impl: FAILED"; fail=1; }
done
echo "Built files in target/:"; find "$HERE/target" -type f -newer "$HERE/build_all.sh" 2>/dev/null | sed "s#^$HERE/#  #" | sort
exit $fail
