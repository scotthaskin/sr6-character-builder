#!/usr/bin/env bash
# Build the Linux program: one binary SR6CharacterBuilder for glibc 2.28+ (cargo-zigbuild with zig as the linker, from
# .toolchain/venv). At run time it needs GTK 3 and WebKitGTK 4.1 (libwebkit2gtk-4.1-0: Ubuntu 22.04+, Debian 12+,
# Fedora 36+; most desktops have it). Ends with a copy in <repo>/target/rust/linux/.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
cd "$HERE"
T="$HERE/.toolchain"
# its own target folder: cargo locks the folder, so sharing one made the Windows and Linux builds wait for each other
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HERE/target/linux}"
[ -x "$T/linux-sys/bin/pkg-config" ] || "$HERE/tools/setup_linux_sys.sh"
export RUSTUP_HOME="$T/rustup" PATH="$T/linux-sys/bin:$T/venv/bin:$T/cargo/bin:$PATH"
cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.28 --bin SR6CharacterBuilder
BIN="$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/release/SR6CharacterBuilder"
need=$(objdump -T "$BIN" | grep -o 'GLIBC_[0-9.]*' | sort -V -u | tail -1)
[ "$need" = "GLIBC_2.28" ] || [ "$(printf '%s\nGLIBC_2.28\n' "$need" | sort -V | tail -1)" = "GLIBC_2.28" ] || { echo "Needs $need, more than 2.28"; exit 1; }
[ -z "${SR6_NO_COPY:-}" ] || { echo "Built: $BIN (not copied; needs $need)"; exit 0; }
TARGET="$(dirname "$(dirname "$HERE")")/target/rust/linux"
mkdir -p "$TARGET"
cp "$BIN" "$TARGET/"
ls -l "$TARGET/SR6CharacterBuilder"
echo "Built: $TARGET/SR6CharacterBuilder (OK: needs $need, plus GTK 3 / WebKitGTK 4.1)"
