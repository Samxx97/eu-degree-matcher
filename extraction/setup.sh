#!/bin/sh 
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

install_uv() {

    if command -v uv >/dev/null 2>&1; then
        return 0
    fi

    curl -LsSf https://astral.sh/uv/install.sh | sh

    command -v uv >/dev/null 2>&1 
}

install_uv

