# Ambiente comum dos testes no Wine: tela virtual Xvfb (nada aparece no seu monitor).
# Uso: source testes/ambiente.sh ; depois `parar_tudo` no fim.
RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SAIDA="${SAIDA:-$RAIZ/testes/saida}"
mkdir -p "$SAIDA"
export WINEPREFIX="${WINEPREFIX:-$HOME/.cache/league-to-talk-wine}"
export WINEDLLOVERRIDES="mscoree,mshtml="
export WINEDEBUG=-all
export DISPLAY=:77
XT="$RAIZ/ferramentas/xteste/target/release/xteste"
EX="$RAIZ/target/x86_64-pc-windows-gnu/release"
[ -x "$XT" ] || (cd "$RAIZ/ferramentas/xteste" && cargo build -q --release)
Xvfb :77 -screen 0 1280x800x24 -nolisten tcp >/dev/null 2>&1 &
XVFB_PID=$!
sleep 1
# Processos do Wine começam com o caminho do .exe; ancorar no começo evita
# casar com o próprio shell que rodou o teste (que só cita o nome no meio).
app_vivo() { pgrep -f '^[^ ]*/league-to-talk\.exe' >/dev/null; }
matar_app() { pkill -f '^[^ ]*/league-to-talk\.exe' 2>/dev/null; }
parar_tudo() {
  matar_app; pkill -f '^[^ ]*/lol_falso\.exe' 2>/dev/null
  wineserver -k 2>/dev/null || true
  kill "$XVFB_PID" 2>/dev/null || true
}
trap parar_tudo EXIT

# Fala sintética para o modo de voz: silêncio, frase, pausa longa, frase, silêncio.
FALA="$SAIDA/fala.wav"
if [ ! -f "$FALA" ]; then
  espeak-ng -v pt-br -s 150 -w "$SAIDA/frase.wav" "vamos no dragão agora, eu vou na frente" 2>/dev/null
  python3 -I - "$SAIDA/frase.wav" "$FALA" <<'PY'
import sys, wave
src = wave.open(sys.argv[1]); p = src.getparams(); frase = src.readframes(p.nframes)
silencio = lambda s: b"\0\0" * int(p.framerate * s)
out = wave.open(sys.argv[2], "wb"); out.setparams(p)
out.writeframes(silencio(1.5) + frase + silencio(2.5) + frase + silencio(3.0)); out.close()
PY
fi
