#!/usr/bin/env bash
# Percorre o guia da primeira vez (versão Linux, mesmo código de tela) e tira prints.
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
export LTT_PASTA="$SAIDA/config-guia"; rm -rf "$LTT_PASTA"; mkdir -p "$LTT_PASTA"
LTT_AUDIO_ARQUIVO="$FALA" "$RAIZ/target/debug/league-to-talk" > "$SAIDA/guia.log" 2>&1 &
sleep 5
J=$("$XT" janelas | grep "League to Talk" | head -1 | awk '{print $2}')
WX=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\1/'); WY=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/')
echo "janela $J"
shot() { sleep "${2:-0.6}"; "$XT" print "$SAIDA/guia-$1.png" "$WX" "$((WY<0?0:WY))" 360 560; }
cfg() { python3 -I -c "import json,sys; d=json.load(open(sys.argv[1])); print(eval(sys.argv[2]))" "$LTT_PASTA/config.json" "$1" 2>/dev/null; }
shot 0-abertura 0.5
"$XT" clicar $((WX+180)) $((WY+494)); shot 1-como 1.2
"$XT" clicar $((WX+180)) $((WY+510)); shot 2-tecla-esperando 1
"$XT" tecla 55 toca; shot 2-tecla-escolhida 1
echo "tecla escolhida: $(cfg "d['tecla_sua']")"
"$XT" clicar $((WX+180)) $((WY+510)); shot 3-lol 1
"$XT" clicar $((WX+180)) $((WY+510)); shot 3-lol-contando 2.2
sleep 4; shot 3-lol-gravou 0.3
"$XT" clicar $((WX+90)) $((WY+510)); shot 4-modo 1
"$XT" clicar $((WX+180)) $((WY+16+52+56+80*3+36)); shot 4-modo-voz 1
echo "modo: $(cfg "d['modo']")"
"$XT" clicar $((WX+180)) $((WY+510)); shot 5-pronto 1.5
"$XT" clicar $((WX+180)) $((WY+510)); sleep 1.5
J=$("$XT" janelas | grep "League to Talk" | head -1 | awk '{print $2}')
"$XT" print "$SAIDA/guia-6-principal.png" "$WX" 0 360 800
echo "configurado: $(cfg "d['configurado']")  janela agora: $J"
# Engrenagem: abre os ajustes.
WY2=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/'); WY2=$((WY2<0?0:WY2))
"$XT" clicar $((WX+282)) $((WY2+40)); sleep 1
J=$("$XT" janelas | grep "League to Talk" | head -1 | awk '{print $2}'); echo "ajustes: $J"
"$XT" print "$SAIDA/guia-7-ajustes.png" "$WX" 0 360 800
