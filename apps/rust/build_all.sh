#!/usr/bin/env bash
# Build the Rust app for Windows and Linux; both end in <repo>/target/rust/<platform>/. Bumps the patch version first
# (Cargo.toml) and puts it back if anything fails; SR6_NO_BUMP=1 builds the version as it is (a release). Runs the spreadsheet comparison and the interaction tests first. Logs: dist/*.log
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
cd "$HERE"
mkdir -p dist
export TMPDIR="${SR6_TMPDIR:-$HOME/.cache/sr6-tmp}"; mkdir -p "$TMPDIR"          # temp files on disk, not the small RAM /tmp
T="$HERE/.toolchain"
[ -x "$T/linux-sys/bin/pkg-config" ] || "$HERE/tools/setup_linux_sys.sh"
export RUSTUP_HOME="$T/rustup" PATH="$T/linux-sys/bin:$T/node/bin:$T/venv/bin:$T/cargo/bin:$PATH"
OLD="$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' Cargo.toml | head -1)"
IFS=. read -r MA MI PA <<< "$OLD"
case "${SR6_BUMP:-patch}" in          # SR6_BUMP=minor / major (the user asks for those); default patch
    minor) NEW="$MA.$((MI + 1)).0";; major) NEW="$((MA + 1)).0.0";; *) NEW="$MA.$MI.$((PA + 1))";; esac
[ -n "${SR6_VERSION:-}" ] && NEW="$SR6_VERSION"          # an exact version, when the user asks for one (e.g. SR6_VERSION=0.6.0)
[ -n "${SR6_NO_BUMP:-}" ] && NEW="$OLD"
sed -i "0,/^version = \"$OLD\"/s//version = \"$NEW\"/" Cargo.toml
echo "Version $OLD -> $NEW"
fail() { sed -i "0,/^version = \"$NEW\"/s//version = \"$OLD\"/" Cargo.toml; echo "Build failed: version put back to $OLD"; exit 1; }
echo "== Front end (TypeScript)"
(cd web && { [ -d node_modules ] || npm ci --no-audit --no-fund; } && npm run build --silent) > dist/web.log 2>&1 || { tail -20 dist/web.log; fail; }
export SR6_WEB_BUILT=1          # built once here; the parallel builds below don't rebuild it
# Tests and both platform builds run at the same time, each in its own target folder (cargo locks a target folder);
# the programs are copied to <repo>/target/rust/ only when all three succeed.
echo "== Tests, Windows and Linux builds (in parallel)"
tests() {
    export CARGO_TARGET_DIR="$HERE/target/host"
    cargo build --profile quick --bin sr6compute > dist/tests.log 2>&1 || { tail -20 dist/tests.log; return 1; }
    # the rules against the LibreOffice-calculated spreadsheet (Rust is the reference app; Python / C++ are frozen)
    ../../builder/venv/bin/python tests/test_vs_spreadsheet.py 40 "$RANDOM" target/host/quick/sr6compute > dist/parity.log 2>&1 || { tail -20 dist/parity.log; return 1; }
    cargo test --profile quick --lib >> dist/tests.log 2>&1 || { grep -E "panicked|FAILED" dist/tests.log | head; return 1; }
}
tests & t=$!
SR6_NO_COPY=1 "$HERE/build_windows.sh" > dist/build-windows.log 2>&1 & w=$!
SR6_NO_COPY=1 "$HERE/build_linux.sh" > dist/build-linux.log 2>&1 & l=$!
wait $t; ts=$?
wait $w; ws=$?
wait $l; ls_=$?
OUT="$(dirname "$(dirname "$HERE")")/target/rust"
ok=0
if [ $ts -eq 0 ]; then tail -1 dist/parity.log; grep "test result" dist/tests.log | tail -1; else echo "Tests: FAILED (see dist/tests.log, dist/parity.log)"; ok=1; fi
if [ $ws -eq 0 ]; then echo "Windows: OK"; else echo "Windows: FAILED (see dist/build-windows.log)"; ok=1; fi
if [ $ls_ -eq 0 ]; then echo "Linux:   OK ($(grep -o 'needs GLIBC_[0-9.]*' dist/build-linux.log))"; else echo "Linux:   FAILED (see dist/build-linux.log)"; ok=1; fi
[ $ok -eq 0 ] || fail
mkdir -p "$OUT/windows" "$OUT/linux"
cp target/win/x86_64-pc-windows-msvc/release/SR6CharacterBuilder.exe "$OUT/windows/"
cp target/linux/x86_64-unknown-linux-gnu/release/SR6CharacterBuilder "$OUT/linux/"
echo "Copied to $OUT/windows/SR6CharacterBuilder.exe and $OUT/linux/SR6CharacterBuilder"
echo "Built version $NEW"
