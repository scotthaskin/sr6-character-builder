#!/usr/bin/env bash
# Build the Windows program on Linux: one self-contained SR6CharacterBuilder.exe, cross-compiled for the MSVC target with
# cargo-xwin (Microsoft's CRT / Windows SDK libraries, downloaded into .toolchain/xwin; XWIN_ACCEPT_LICENSE=1 accepts
# their license, as the user chose) and rust-lld, so the WebView2 loader is linked in statically. Resources (icon,
# version) go through MinGW's windres. Needs Windows 10/11 (WebView2 runtime). Ends with a copy in
# <repo>/target/rust/windows/.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
cd "$HERE"
T="$HERE/.toolchain"
# its own target folder: cargo locks the folder, so sharing one made the Windows and Linux builds wait for each other
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HERE/target/win}"
mkdir -p "$T/llvm-bin"
[ -e "$T/llvm-bin/llvm-rc" ] || ln -sf "$(ls /usr/bin/llvm-rc* | head -1)" "$T/llvm-bin/llvm-rc"
export RUSTUP_HOME="$T/rustup" PATH="$T/llvm-bin:$T/cargo/bin:$T/venv/bin:$PATH" XWIN_ACCEPT_LICENSE=1 XWIN_CACHE_DIR="$T/xwin" \
       RC_x86_64_pc_windows_msvc=x86_64-w64-mingw32-windres
cargo xwin build --release --target x86_64-pc-windows-msvc --bin SR6CharacterBuilder
EXE="$CARGO_TARGET_DIR/x86_64-pc-windows-msvc/release/SR6CharacterBuilder.exe"
bad=$(x86_64-w64-mingw32-objdump -p "$EXE" | awk '/DLL Name/ {print $3}' | grep -viE '^api-ms-|^(kernel32|ntdll|user32|gdi32|shell32|ole32|oleaut32|advapi32|dwmapi|imm32|uxtheme|uiautomationcore|bcryptprimitives|shlwapi|comctl32|ws2_32|userenv|bcrypt|winmm|version|setupapi|propsys|combase|dwrite|crypt32|secur32|ncrypt)\.dll$' || true)
[ -z "$bad" ] || { echo "The .exe needs non-system DLLs: $bad"; exit 1; }
[ -z "${SR6_NO_COPY:-}" ] || { echo "Built: $EXE (not copied)"; exit 0; }
TARGET="$(dirname "$(dirname "$HERE")")/target/rust/windows"
mkdir -p "$TARGET"
cp "$EXE" "$TARGET/"
ls -l "$TARGET/SR6CharacterBuilder.exe"
echo "Built: $TARGET/SR6CharacterBuilder.exe"
