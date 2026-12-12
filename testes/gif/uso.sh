#!/usr/bin/env bash
# Grava o GIF do uso normal: o "LoL" simulado à esquerda, o app à direita.
set -uo pipefail
source "$(dirname "$0")/../ambiente.sh"
APP="$EX/league-to-talk.exe"
Q="$SAIDA/gif-uso-quadros"; EV="$SAIDA/gif-uso-eventos.txt"; rm -rf "$Q"; : > "$EV"
export LTT_PASTA="$SAIDA/config-gif-uso"; rm -rf "$LTT_PASTA"; mkdir -p "$LTT_PASTA"
echo '{"modo":"Alternar","som":false,"configurado":true}' > "$LTT_PASTA/config.json"
export LTT_AUDIO_ARQUIVO="$(winepath -w "$FALA" 2>/dev/null)"
export LTT_FICAR_ABERTA=1
ev() { echo "$(date +%s%3N) $*" >> "$EV"; }
janela() { "$XT" janelas | grep "League to Talk" | head -1 | awk '{print $2}'; }
pos() { J=$(janela); WX=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\1/'); WY=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/'); }
lol() { "$XT" clicar 580 560; }          # foco na "partida" (o mouse fica em cima dela)
card() { pos; "$XT" clicar $((WX+264)) $((WY+$1)); sleep 0.3; lol; }   # 123 = 1ª linha, 217 = 2ª
toque() { ev tecla_desce "Mouse 4"; "$XT" botao 8 desce; sleep 0.2; "$XT" botao 8 sobe; ev tecla_sobe "Mouse 4"; }
"$XT" fundo F0F0F0
LOL_FALSO_RET="300,330,560,420" wine "$EX/examples/lol_falso.exe" > /dev/null 2>&1 &
sleep 4
wine "$APP" > /dev/null 2>&1 &
sleep 6
pos; echo "janela $J"; lol; sleep 0.5
"$XT" gravar "$Q" 290 130 985 660 12 24 &
GRAV=$!
ev tecla "Mouse 4"; ev legenda "Liga e desliga: um toque abre, outro fecha"
sleep 1.6; toque; sleep 2.8; toque; sleep 1.8
ev legenda "Segura p/ calar: aberto; segurando, cala"
card 123; sleep 1.8
ev tecla_desce "Mouse 4"; "$XT" botao 8 desce; sleep 2.0; "$XT" botao 8 sobe; ev tecla_sobe "Mouse 4"; sleep 2.0
ev legenda "Pela voz: abre quando você fala"
card 217
wait $GRAV
ls "$Q" | wc -l
