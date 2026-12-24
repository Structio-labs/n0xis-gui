#!/bin/sh
# Copyright (c) 2026 Tymofii Kosovskyi
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
# desktop-entry.sh PROGRAM: put N0xis into this user's application menu, with its icon.
# On Wayland the desktop finds a window's icon only through this entry.
# desktop-entry.sh --remove takes it out again.
set -eu
here=$(cd "$(dirname "$0")/../app" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
id=pro.n0xis.gui
icons=$data/icons/hicolor

# A desktop keeps lists of its own of the entries and the icons, and shows a blank sheet for one that is not on them.
refresh() {
    update-desktop-database -q "$data/applications" 2>/dev/null || true
    touch "$icons"
    # Only a list that is already there: one made here would itself go stale at the next program's icon.
    if [ -e "$icons/icon-theme.cache" ]; then gtk-update-icon-cache -q -f -t "$icons" 2>/dev/null || true; fi
    if command -v kbuildsycoca6 >/dev/null; then
        dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
        kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
    fi
}
if [ "${1:?the program to start, or --remove}" = --remove ]; then
    rm -f "$data/applications/$id.desktop" "$icons/scalable/apps/$id.svg"
    for size in 16 24 32 48 64 128 256 512; do rm -f "$icons/${size}x$size/apps/$id.png"; done
    refresh
    exit
fi
program=$(realpath "$1")
[ -x "$program" ] || { echo "$program is not a program" >&2; exit 1; }
mkdir -p "$data/applications" "$icons/scalable/apps"
for size in 16 24 32 48 64 128 256 512; do
    mkdir -p "$icons/${size}x$size/apps"
    cp "$here/icons/app/n0xis-$size.png" "$icons/${size}x$size/apps/$id.png"
done
cp "$here/icons/app/n0xis.svg" "$icons/scalable/apps/$id.svg"
sed "s|^Exec=n0xis-ui|Exec=\"$program\"|" "$here/linux/$id.desktop" > "$data/applications/$id.desktop"
refresh
