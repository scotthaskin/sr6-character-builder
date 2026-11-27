#!/usr/bin/env bash
# Makes .toolchain/linux-sys: a pkg-config stand-in (tools/pkg-config) and lib/libX.so links to the installed GTK 3 /
# WebKitGTK 4.1 runtime libraries, so the Tauri -sys crates link on a machine without the -dev packages (no sudo here).
# With the real packages (libwebkit2gtk-4.1-dev, pkg-config) installed this isn't needed.
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
D="$HERE/.toolchain/linux-sys"
L=/usr/lib/x86_64-linux-gnu
mkdir -p "$D/bin" "$D/lib"
cp "$HERE/tools/pkg-config" "$D/bin/pkg-config"
chmod +x "$D/bin/pkg-config"
for l in glib-2.0 gobject-2.0 gio-2.0 gmodule-2.0 cairo cairo-gobject pango-1.0 pangocairo-1.0 gdk_pixbuf-2.0 atk-1.0 gdk-3 gtk-3 \
         webkit2gtk-4.1 javascriptcoregtk-4.1 soup-3.0 harfbuzz X11; do
  f=$(ls "$L"/lib$l.so.* 2>/dev/null | head -1) || true
  [ -n "$f" ] || { echo "Missing runtime library lib$l (install libwebkit2gtk-4.1-0 / libgtk-3-0)"; exit 1; }
  ln -sf "$f" "$D/lib/lib$l.so"
done
echo "OK: $D"
