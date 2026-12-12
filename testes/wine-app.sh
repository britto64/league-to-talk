#!/usr/bin/env bash
# Teste de ponta a ponta no Wine, numa tela virtual: o app de verdade (.exe)
# controlando a F13 do "LoL falso" em cada modo. Mouse 4 = botão 8 do X.
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
APP="$EX/voz-lol.exe"
LOL="$EX/examples/lol_falso.exe"
export VOZLOL_PASTA="$SAIDA/config-wine"
FALHAS=0

# Conta quantas vezes a F13 desceu/subiu no LoL falso desde a linha $1.
f13() { tail -n +"$1" "$SAIDA/lol.log" | grep -cE "mensagem $2 +vk=0x7c"; }
linhas() { wc -l < "$SAIDA/lol.log"; }
# Estado global da tecla (GetAsyncKeyState): vale mesmo com outra janela na frente.
async() { tail -n +"$1" "$SAIDA/lol.log" | grep -cE "async F13 $2"; }
confere() { # nome esperado obtido
  if [ "$2" = "$3" ]; then echo "OK   $1 ($3)"; else echo "ERRO $1: esperava $2, veio $3"; FALHAS=$((FALHAS+1)); fi
}
abrir_app() { # modo [extra]
  mkdir -p "$VOZLOL_PASTA"
  echo "{\"modo\":\"$1\",\"som\":false,\"configurado\":true}" > "$VOZLOL_PASTA/config.json"
  wine "$APP" --bandeja > "$SAIDA/app-$1.log" 2>&1 &
  sleep 3
}
fechar_app() {
  wine "$APP" --sair >/dev/null 2>&1; sleep 1.5
  if app_vivo; then echo "ERRO o app não saiu com --sair"; FALHAS=$((FALHAS+1)); matar_app; sleep 1; fi
}

wine "$LOL" > "$SAIDA/lol.log" 2>/dev/null &
sleep 4
"$XT" clicar 300 250; sleep 0.5

echo "== Liga e desliga"
abrir_app Alternar; "$XT" clicar 300 250; sleep 0.3
n=$(linhas); "$XT" botao 8 toca; sleep 0.4
confere "1º toque abre" 1 "$(f13 $n DESCE)"
confere "1º toque não solta" 0 "$(f13 $n SOBE)"
n=$(linhas); "$XT" botao 8 toca; sleep 0.4
confere "2º toque fecha" 1 "$(f13 $n SOBE)"
n=$(linhas); "$XT" tecla 55 toca; "$XT" botao 9 toca; sleep 0.4
confere "outras teclas não mexem" 0 "$(f13 $n DESCE)"
fechar_app

echo "== Segura para calar"
n=$(linhas); abrir_app SegurarParaCalar; "$XT" clicar 300 250; sleep 0.5
confere "abre sozinho com o LoL na frente" 1 "$(f13 $n DESCE)"
n=$(linhas); "$XT" botao 8 desce; sleep 0.4
confere "segurar cala" 1 "$(f13 $n SOBE)"
n=$(linhas); "$XT" botao 8 sobe; sleep 0.4
confere "soltar volta a abrir" 1 "$(f13 $n DESCE)"
n=$(linhas); fechar_app; sleep 0.5
confere "fechar o app solta a tecla" 1 "$(f13 $n SOBE)"

echo "== Sempre aberto + só no LoL"
n=$(linhas); abrir_app SempreAberto; "$XT" clicar 300 250; sleep 0.5
confere "abre" 1 "$(f13 $n DESCE)"
wine notepad > /dev/null 2>&1 & sleep 3
n=$(linhas); "$XT" janelas > "$SAIDA/janelas.txt"
NOTE=$(grep -i "bloco\|notepad\|untitled\|sem título" "$SAIDA/janelas.txt" | head -1 | awk '{print $2}')
if [ -n "$NOTE" ]; then
  X=$(echo "$NOTE" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\1/'); Y=$(echo "$NOTE" | sed 's/.*+\([0-9-]*\)+\([0-9-]*\)/\2/')
  "$XT" clicar 720 520; sleep 0.6   # dentro do Bloco de Notas, fora do LoL
  confere "outra janela na frente solta" 1 "$(async $n SOBE)"
  pkill -f "^[^ ]*notepad"; sleep 1
  n=$(linhas); "$XT" clicar 300 250; sleep 0.6
  confere "voltou ao LoL, abre de novo" 1 "$(f13 $n DESCE)"
else
  echo "AVISO: bloco de notas não apareceu; pulei o teste de foco"; cat "$SAIDA/janelas.txt"
fi
pkill -f "^[^ ]*notepad"
fechar_app

echo "== Pela voz (fala sintética no lugar do microfone)"
n=$(linhas)
VOZLOL_AUDIO_ARQUIVO="$(winepath -w "$FALA" 2>/dev/null)" abrir_app Voz
"$XT" clicar 300 250
sleep 9
ABRIU=$(f13 $n DESCE); FECHOU=$(f13 $n SOBE)
echo "     abriu ${ABRIU}x e fechou ${FECHOU}x em 9 s de fala (2 frases)"
[ "$ABRIU" -ge 2 ] && [ "$ABRIU" -le 6 ] && echo "OK   voz abre nas frases" || { echo "ERRO voz"; FALHAS=$((FALHAS+1)); }
tail -n +"$n" "$SAIDA/lol.log" | grep "vk=0x7c" | grep mensagem | head -12
fechar_app

echo "== $FALHAS falha(s)"
exit $FALHAS
