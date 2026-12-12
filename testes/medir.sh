#!/usr/bin/env bash
# Mede CPU e memória do .exe no Wine (parado, no modo voz e com a janela aberta)
# e confere se o bipe é tocado.
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
APP="$EX/voz-lol.exe"
export VOZLOL_PASTA="$SAIDA/config-medir"; mkdir -p "$VOZLOL_PASTA"
pid() { pgrep -f '^[^ ]*/voz-lol\.exe' | head -1; }
medir() { # rótulo segundos
  local p; p=$(pid); local hz; hz=$(getconf CLK_TCK)
  local a; a=$(awk '{print $14+$15}' /proc/$p/stat); sleep "$2"
  local b; b=$(awk '{print $14+$15}' /proc/$p/stat)
  local rss; rss=$(awk '/VmRSS/ {print $2}' /proc/$p/status)
  echo "$1: CPU $(python3 -I -c "print(f'{($b-$a)/$hz/$2*100:.2f}')")% de um núcleo, memória $((rss/1024)) MB"
}
wine "$EX/examples/lol_falso.exe" > /dev/null 2>&1 &
sleep 4; "$XT" clicar 300 250   # uma janela do Wine com foco, para o Mouse 4 chegar
echo '{"modo":"Alternar","som":true}' > "$VOZLOL_PASTA/config.json"
WINEDEBUG=+winmm wine "$APP" --bandeja > "$SAIDA/medir-app.log" 2>&1 &
sleep 5
medir "parado na bandeja (liga e desliga)" 10
"$XT" botao 8 toca; sleep 0.5; "$XT" botao 8 toca; sleep 0.5
echo "bipes tocados: $(grep -ci 'PlaySound' "$SAIDA/medir-app.log") chamada(s) no log do winmm (esperado: 2)"
grep -i 'PlaySound' "$SAIDA/medir-app.log" | head -2 | cut -c1-120
wine "$APP" --sair; sleep 2

echo '{"modo":"Voz","configurado":true}' > "$VOZLOL_PASTA/config.json"
VOZLOL_AUDIO_ARQUIVO="$(winepath -w "$FALA")" wine "$APP" --bandeja > /dev/null 2>&1 &
sleep 5
medir "modo voz com filtro de ruído (ouvindo fala)" 10
wine "$APP" > /dev/null 2>&1; sleep 3   # 2ª cópia: pede para abrir a janela
medir "modo voz com a janela aberta (medidor andando)" 10
wine "$APP" --sair; sleep 2
ls -l "$APP" | awk '{printf "tamanho do .exe: %.1f MB\n", $5/1048576}'
