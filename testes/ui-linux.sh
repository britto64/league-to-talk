#!/usr/bin/env bash
# Abre a janela (versão Linux, mesmo código de tela) numa tela virtual e tira prints.
# Uso: testes/ui-linux.sh [modo]   modo = Alternar | SegurarParaCalar | SempreAberto | Voz
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
MODO="${1:-Alternar}"
export LTT_PASTA="$SAIDA/config-linux"; mkdir -p "$LTT_PASTA"
echo "{\"modo\":\"$MODO\",\"configurado\":true}" > "$LTT_PASTA/config.json"
LTT_AUDIO_ARQUIVO="$FALA" LTT_FICAR_ABERTA=1 "$RAIZ/target/debug/league-to-talk" > "$SAIDA/ui-linux.log" 2>&1 &
sleep 5
"$XT" janelas | head -5
"$XT" print "$SAIDA/ui-$MODO.png" 0 0 1280 800
