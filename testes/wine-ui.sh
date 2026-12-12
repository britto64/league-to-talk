#!/usr/bin/env bash
# A janela e a bandeja no Wine: prints e cliques de verdade.
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
APP="$EX/voz-lol.exe"
export VOZLOL_PASTA="$SAIDA/config-ui"; rm -rf "$VOZLOL_PASTA"; mkdir -p "$VOZLOL_PASTA"
echo '{"configurado":true}' > "$VOZLOL_PASTA/config.json"
export VOZLOL_AUDIO_ARQUIVO="$(winepath -w "$FALA" 2>/dev/null)"
cfg() { python3 -I -c "import json,sys; d=json.load(open(sys.argv[1])); print(eval(sys.argv[2]))" "$VOZLOL_PASTA/config.json" "$1" 2>/dev/null; }
janela() { "$XT" janelas | grep "Voz LoL" | head -1 | awk '{print $2}'; }
pos() { J=$(janela); WX=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\1/'); WY=$(echo "$J" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/'); }
vivo() { app_vivo && echo sim || echo não; }

wine "$APP" > "$SAIDA/ui-app.log" 2>&1 &
sleep 6
"$XT" janelas > "$SAIDA/ui-janelas.txt"; cat "$SAIDA/ui-janelas.txt"
pos; echo "janela em $WX,$WY"
"$XT" print "$SAIDA/w1-inicio.png"

# Clicar no card "Pela voz" (2ª linha, 2ª coluna).
"$XT" clicar $((WX+265)) $((WY+215)); sleep 1.5
echo "modo depois do clique: $(cfg "d['modo']")"
pos; "$XT" print "$SAIDA/w2-voz.png"

# Pílula da sua tecla: clicar e apertar V.
J=$(janela); ALT=$(echo "$J" | sed 's/^[0-9]*x\([0-9]*\)+.*/\1/')
"$XT" clicar $((WX+80)) $((WY+ALT-50)); sleep 0.8
"$XT" print "$SAIDA/w3-capturando.png"
"$XT" tecla 55 toca; sleep 1
echo "tecla_sua depois de apertar V: $(cfg "d['tecla_sua']")"
"$XT" print "$SAIDA/w4-tecla-nova.png"

# Fechar no X: a janela some, o app continua.
pos; "$XT" clicar $((WX+326)) $((WY+32)); sleep 1.5
echo "janela depois de fechar: [$(janela)]  app vivo: $(vivo)"
"$XT" print "$SAIDA/w5-fechada.png"

# Clicar no ícone da bandeja (a bandeja do Wine fica no canto de cima).
"$XT" clicar 13 39; sleep 2.5
echo "janela depois do clique na bandeja: [$(janela)]"
"$XT" print "$SAIDA/w6-reaberta.png"
# Fecha com Esc (clica no título antes, para a janela ter o foco).
pos; "$XT" clicar $((WX+150)) $((WY+32)); sleep 0.5
"$XT" tecla 9 toca; sleep 1.5
echo "janela depois do Esc: [$(janela)]  app vivo: $(vivo)"

# Menu do botão direito: print e escolher o 1º modo.
"$XT" mover 13 39; "$XT" botao 3 toca; sleep 1.5
"$XT" print "$SAIDA/w7-menu.png" 0 0 400 260
"$XT" clicar 60 12; sleep 1      # "Liga e desliga"
echo "modo depois do menu: $(cfg "d['modo']")"

# Sair pelo menu.
"$XT" mover 13 39; "$XT" botao 3 toca; sleep 1.5
"$XT" clicar 45 111; sleep 2.5      # "Sair"
echo "app vivo depois de Sair no menu: $(vivo)"

# Abrir de novo e sair pela segunda cópia.
wine "$APP" --bandeja > /dev/null 2>&1 & sleep 4
echo "app vivo depois de abrir: $(vivo)"
wine "$APP" --sair >/dev/null 2>&1; sleep 2
echo "app vivo depois de --sair: $(vivo)"
