#!/usr/bin/env bash
# Grava o GIF do guia da primeira vez (Wine, tela virtual, .exe de verdade).
set -uo pipefail
source "$(dirname "$0")/../ambiente.sh"
APP="$EX/league-to-talk.exe"
Q="$SAIDA/gif-guia-quadros"; EV="$SAIDA/gif-guia-eventos.txt"; rm -rf "$Q"; : > "$EV"
export LTT_PASTA="$SAIDA/config-gif-guia"; rm -rf "$LTT_PASTA"; mkdir -p "$LTT_PASTA"
export LTT_AUDIO_ARQUIVO="$(winepath -w "$FALA" 2>/dev/null)"
ev() { echo "$(date +%s%3N) $*" >> "$EV"; }
janela() { "$XT" janelas | grep "League to Talk" | head -1 | awk '{print $2}'; }
"$XT" fundo F0F0F0
LOL_FALSO_RET="20,140,620,420" wine "$EX/examples/lol_falso.exe" > /dev/null 2>&1 &
sleep 4
wine "$APP" > /dev/null 2>&1 &
sleep 6
J=$(janela); WX=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\1/'); WY=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/')
echo "janela $J"
# Ponto neutro: em cima do título (não é botão). O teclado vai para a janela sob o mouse.
neutro() { "$XT" mover $((WX+300)) $((WY+80)); }
ativar() { "$XT" clicar $((WX+300)) $((WY+80)); sleep 0.3; }
neutro
"$XT" gravar "$Q" $((WX-10)) 120 380 676 12 40 &
GRAV=$!
sleep 2.8; "$XT" clicar $((WX+180)) $((WY+494)); neutro    # Vamos lá
sleep 4.2; "$XT" clicar $((WX+180)) $((WY+510)); neutro    # Continuar
sleep 1.8; ev tecla_desce V; "$XT" tecla 55 desce; sleep 0.25; "$XT" tecla 55 sobe; ev tecla_sobe V
sleep 2.2; "$XT" clicar $((WX+180)) $((WY+510)); neutro    # Continuar
sleep 2.2; "$XT" clicar $((WX+180)) $((WY+510))                       # Enviar F13
sleep 0.8; "$XT" clicar 300 300; "$XT" mover 330 320                 # vai para o "LoL"
sleep 5.6; ativar; "$XT" clicar $((WX+90)) $((WY+510)); neutro     # Gravou
sleep 1.8; "$XT" clicar $((WX+180)) $((WY+16+52+56+80*3+36)); neutro  # Pela voz
sleep 3.2; "$XT" clicar $((WX+180)) $((WY+510)); neutro    # Continuar
sleep 3.4; "$XT" clicar $((WX+180)) $((WY+510)); "$XT" mover 5 795    # Começar
wait $GRAV
ls "$Q" | wc -l
