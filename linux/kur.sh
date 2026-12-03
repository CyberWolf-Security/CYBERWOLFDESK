#!/bin/sh
# CYBERWOLF DESK - Linux kurulum (terminal acmadan baslatir)
set -e
SRC=$(cd "$(dirname "$0")" && pwd)
PREFIX=${PREFIX:-/usr/local}

install -d "$PREFIX/bin" "$PREFIX/share/applications" "$PREFIX/share/icons/hicolor/256x256/apps"
install -m 755 "$SRC/cwdesk" "$PREFIX/bin/cwdesk"

ICON=""
[ -f "$SRC/kurt.png" ] && ICON="$SRC/kurt.png"
[ -z "$ICON" ] && [ -f "$SRC/cwdesk.png" ] && ICON="$SRC/cwdesk.png"
if [ -n "$ICON" ]; then
  install -m 644 "$ICON" "$PREFIX/share/icons/hicolor/256x256/apps/cwdesk.png"
fi

sed "s|^Exec=.*|Exec=$PREFIX/bin/cwdesk|" "$SRC/cwdesk.desktop" \
  > "$PREFIX/share/applications/cwdesk.desktop"
chmod 644 "$PREFIX/share/applications/cwdesk.desktop"

command -v update-desktop-database >/dev/null 2>&1 && \
  update-desktop-database "$PREFIX/share/applications" 2>/dev/null || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && \
  gtk-update-icon-cache -f -t "$PREFIX/share/icons/hicolor" 2>/dev/null || true

echo "KURULDU: $PREFIX/bin/cwdesk"
echo "MENU: Uygulamalar -> CYBERWOLF DESK (terminal acmaz)"
