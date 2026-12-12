#!/usr/bin/env bash
# Quem tinha a 0.1.0 ("Voz LoL"): a config e o "abrir com o Windows" vêm junto.
set -uo pipefail
source "$(dirname "$0")/ambiente.sh"
APP="$EX/league-to-talk.exe"
unset LTT_PASTA
FALHAS=0
confere() { if [ "$2" = "$3" ]; then echo "OK   $1 ($3)"; else echo "ERRO $1: esperava $2, veio $3"; FALHAS=$((FALHAS+1)); fi; }
wineboot -i >/dev/null 2>&1
ROAM="$(winepath -u 'C:\users' 2>/dev/null)/$USER/AppData/Roaming"
rm -rf "$ROAM/LeagueToTalk"; mkdir -p "$ROAM/VozLoL"
echo '{"modo":"SempreAberto","som":false,"configurado":true}' > "$ROAM/VozLoL/config.json"
RUN='HKCU\Software\Microsoft\Windows\CurrentVersion\Run'
wine reg delete "$RUN" /v LeagueToTalk /f >/dev/null 2>&1
wine reg add "$RUN" /v VozLoL /d 'C:\antigo\voz-lol.exe --bandeja' /f >/dev/null 2>&1
wine "$APP" --bandeja >/dev/null 2>&1 &
sleep 5
wine "$APP" --sair >/dev/null 2>&1; sleep 2
confere "config antiga copiada para a pasta nova" SempreAberto "$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['modo'])" "$ROAM/LeagueToTalk/config.json" 2>/dev/null)"
confere "entrada antiga do Run apagada" 0 "$(wine reg query "$RUN" 2>/dev/null | grep -c VozLoL)"
confere "entrada nova aponta para o .exe novo" 1 "$(wine reg query "$RUN" 2>/dev/null | grep LeagueToTalk | grep -c 'league-to-talk.exe" --bandeja')"
wine reg query "$RUN" 2>/dev/null | grep -i "league\|voz"
wine reg delete "$RUN" /v LeagueToTalk /f >/dev/null 2>&1
echo "== $FALHAS falha(s)"; exit $FALHAS
