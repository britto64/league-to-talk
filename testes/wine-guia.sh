#!/usr/bin/env bash
# O guia da primeira vez no Wine, com o "LoL falso" aberto.
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
APP="$EX/voz-lol.exe"
export VOZLOL_PASTA="$SAIDA/config-wguia"; rm -rf "$VOZLOL_PASTA"; mkdir -p "$VOZLOL_PASTA"
export VOZLOL_AUDIO_ARQUIVO="$(winepath -w "$FALA" 2>/dev/null)"
FALHAS=0
confere() { if [ "$2" = "$3" ]; then echo "OK   $1 ($3)"; else echo "ERRO $1: esperava $2, veio $3"; FALHAS=$((FALHAS+1)); fi; }
cfg() { python3 -I -c "import json,sys; d=json.load(open(sys.argv[1])); print(eval(sys.argv[2]))" "$VOZLOL_PASTA/config.json" "$1" 2>/dev/null; }
janela() { "$XT" janelas | grep "Voz LoL" | head -1 | awk '{print $2}'; }

wine "$EX/examples/lol_falso.exe" > "$SAIDA/lol-guia.log" 2>/dev/null &
sleep 4
wine "$APP" > /dev/null 2>&1 &
sleep 6
J=$(janela); WX=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\1/'); WY=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/')
echo "janela do guia: $J"
"$XT" clicar $((WX+180)) $((WY+494)); sleep 1          # Vamos lá
"$XT" clicar $((WX+180)) $((WY+510)); sleep 1.2        # Continuar → sua tecla (já esperando)
"$XT" tecla 55 toca; sleep 1.2                         # V
"$XT" print "$SAIDA/wguia-tecla.png" "$WX" "$WY" 360 552
"$XT" clicar $((WX+180)) $((WY+510)); sleep 1          # Continuar → no LoL
"$XT" clicar $((WX+180)) $((WY+510)); sleep 0.5        # Enviar F13
"$XT" clicar 300 250                                   # vai para o LoL falso
sleep 6.5
confere "guia continua aberto depois de ir ao LoL" sim "$([ -n "$(janela)" ] && echo sim || echo não)"
confere "LoL falso recebeu a F13 (desce+sobe)" 2 "$(grep -cE 'mensagem (DESCE|SOBE) +vk=0x7c' "$SAIDA/lol-guia.log")"
"$XT" print "$SAIDA/wguia-gravou.png" "$WX" "$WY" 360 552
"$XT" clicar $((WX+90)) $((WY+510)); sleep 1           # Gravou
"$XT" clicar $((WX+180)) $((WY+16+52+56+80*3+36)); sleep 0.8   # Pela voz
"$XT" clicar $((WX+180)) $((WY+510)); sleep 1          # Continuar → pronto
"$XT" clicar $((WX+180)) $((WY+510)); sleep 2          # Começar
confere "terminou o guia" True "$(cfg "d['configurado']")"
confere "tecla escolhida no guia" 86 "$(cfg "d['tecla_sua']['Teclado']['vk']")"
confere "modo escolhido no guia" Voz "$(cfg "d['modo']")"
J=$(janela); echo "janela depois: $J"
WY2=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/'); ALT=$(echo "$J" | sed 's/^[0-9]*x\([0-9]*\)+.*/\1/')
"$XT" print "$SAIDA/wguia-principal.png" "$WX" "$WY2" 360 "$ALT"
echo "== $FALHAS falha(s)"; exit $FALHAS
