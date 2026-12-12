#!/usr/bin/env bash
# Fase 0 no Wine: segurar o Mouse 4 tem que segurar a F13 no "LoL falso".
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
wine "$EX/examples/lol_falso.exe" > "$SAIDA/lol.log" 2>/dev/null &
sleep 4
wine "$EX/examples/fase0.exe" 25 > "$SAIDA/fase0.log" 2>/dev/null &
sleep 4
"$XT" janelas
"$XT" clicar 300 250          # foco no LoL falso
sleep 1
"$XT" botao 8 desce           # Mouse 4 (no X é o botão 8)
sleep 0.6
"$XT" print "$SAIDA/fase0-segurando.png" 0 0 720 480
"$XT" botao 8 sobe
sleep 0.5
"$XT" print "$SAIDA/fase0-solto.png" 0 0 720 480
"$XT" tecla 55 toca           # V: não deve mexer na F13
"$XT" botao 9 toca            # Mouse 5: idem
sleep 1
echo "=== LoL falso"; cat "$SAIDA/lol.log"
echo "=== fase0"; cat "$SAIDA/fase0.log"
