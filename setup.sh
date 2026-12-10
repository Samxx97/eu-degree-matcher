#!/bin/sh 
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

install_make() {
    local pkg_debian="$1"
    local pkg_fedora="$2"
    local pkg_arch="$3"

    if command -v make >/dev/null 2>&1; then
        return 0
    fi

    echo "Installiere fehlendes Paket für 'make'..." >&2

    if command -v apt-get >/dev/null 2>&1; then
        sudo apt-get update && sudo apt-get install -y "$pkg_debian"
    elif command -v dnf >/dev/null 2>&1; then
        sudo dnf install -y "$pkg_fedora"
    elif command -v pacman >/dev/null 2>&1; then
        sudo pacman -Sy --noconfirm "$pkg_arch"
    else
        echo "Fehler: Kein unterstützter Paketmanager für '$cmd' gefunden." >&2
        return 1
    fi
}

install_make "build-essential" "make" "base-devel"

echo "Installation ist vorbei!" 
