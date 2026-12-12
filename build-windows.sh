#!/usr/bin/env bash
# Gera o .exe de Windows aqui no Arch, usando o Zig só como linker (sem mingw, sem sudo).
# Uso: ./build-windows.sh [pacote]   (padrão: league-to-talk)
set -euo pipefail
cd "$(dirname "$0")"
ZIG_DIR="$(realpath ../4.Ferramentas/zig-0.15.2/zig-x86_64-linux-0.15.2)"
SHIM="$HOME/.cache/upar-shim"
mkdir -p "$SHIM"
ln -sf /usr/bin/llvm-dlltool "$SHIM/x86_64-w64-mingw32-dlltool"
PERFIL="${PERFIL:-release}"
FLAG=$([ "$PERFIL" = release ] && echo --release || echo "")
PATH="$ZIG_DIR:$SHIM:$PATH" cargo zigbuild $FLAG --target x86_64-pc-windows-gnu "${@:---bins}"
