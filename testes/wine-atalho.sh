#!/usr/bin/env bash
# Botão ▶: 5 s depois, a tecla do LoL é apertada (mesmo fora da partida),
# para a pessoa gravar o atalho no LoL.
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
APP="$EX/voz-lol.exe"
export VOZLOL_PASTA="$SAIDA/config-atalho"; rm -rf "$VOZLOL_PASTA"; mkdir -p "$VOZLOL_PASTA"
echo '{"modo":"Alternar"}' > "$VOZLOL_PASTA/config.json"
wine "$EX/examples/lol_falso.exe" > "$SAIDA/lol-atalho.log" 2>/dev/null &
sleep 4
VOZLOL_FICAR_ABERTA=1 wine "$APP" > /dev/null 2>&1 &
sleep 6
J=$("$XT" janelas | grep "Voz LoL" | head -1 | awk '{print $2}')
WX=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\1/'); WY=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/')
ALT=$(echo "$J" | sed 's/^[0-9]*x\([0-9]*\)+.*/\1/')
"$XT" print "$SAIDA/atalho-antes.png" "$WX" "$WY" 360 "$ALT"
# ▶ fica na 1ª linha do card escuro, na direita.
"$XT" clicar $((WX+310)) $((WY+ALT-102)); sleep 1.2
"$XT" print "$SAIDA/atalho-contando.png" "$WX" "$WY" 360 "$ALT"
"$XT" clicar 200 120            # volta ao LoL falso (fora da janela do app)
T0=$(date +%s.%N)
sleep 6
grep "vk=0x7c" "$SAIDA/lol-atalho.log" | grep mensagem
N=$(grep -cE "mensagem (DESCE|SOBE) +vk=0x7c" "$SAIDA/lol-atalho.log")
[ "$N" = 2 ] && echo "OK   o LoL falso recebeu a F13 (desce e sobe)" || { echo "ERRO esperava desce+sobe, veio $N"; exit 1; }
