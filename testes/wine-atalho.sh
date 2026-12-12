#!/usr/bin/env bash
# Botão ▶: 5 s depois, a tecla do LoL é apertada (mesmo fora da partida),
# para a pessoa gravar o atalho no LoL.
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
APP="$EX/voz-lol.exe"
export VOZLOL_PASTA="$SAIDA/config-atalho"; rm -rf "$VOZLOL_PASTA"; mkdir -p "$VOZLOL_PASTA"
# "Liga e desliga": nada aperta a F13 sozinho, só o botão ▶.
echo '{"modo":"Alternar","configurado":true}' > "$VOZLOL_PASTA/config.json"
FALHAS=0
confere() { if [ "$2" = "$3" ]; then echo "OK   $1 ($3)"; else echo "ERRO $1: esperava $2, veio $3"; FALHAS=$((FALHAS+1)); fi; }
wine "$EX/examples/lol_falso.exe" > "$SAIDA/lol-atalho.log" 2>/dev/null &
sleep 4
VOZLOL_FICAR_ABERTA=1 wine "$APP" > /dev/null 2>&1 &
sleep 6
J=$("$XT" janelas | grep "Voz LoL" | head -1 | awk '{print $2}')
WX=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\1/'); WY=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/')
ALT=$(echo "$J" | sed 's/^[0-9]*x\([0-9]*\)+.*/\1/')
"$XT" print "$SAIDA/atalho-antes.png" "$WX" "$WY" 360 "$ALT"
# ▶ fica no card escuro (o último), na direita: 16 de margem + 16 do card + metade do botão.
"$XT" clicar $((WX+310)) $((WY+ALT-50)); sleep 1.2
"$XT" print "$SAIDA/atalho-contando.png" "$WX" "$WY" 360 "$ALT"
"$XT" clicar 200 120            # volta ao LoL falso (fora da janela do app)
sleep 2
confere "nada antes dos 5 s" 0 "$(grep -cE 'mensagem DESCE +vk=0x7c' "$SAIDA/lol-atalho.log")"
sleep 4
grep "vk=0x7c" "$SAIDA/lol-atalho.log" | grep mensagem
confere "o LoL falso recebeu a F13 (desce e sobe)" 2 "$(grep -cE 'mensagem (DESCE|SOBE) +vk=0x7c' "$SAIDA/lol-atalho.log")"
confere "o modo não mudou" Alternar "$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['modo'])" "$VOZLOL_PASTA/config.json")"
echo "== $FALHAS falha(s)"; exit $FALHAS
