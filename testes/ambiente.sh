# Ambiente comum dos testes no Wine: tela virtual Xvfb (nada aparece no seu monitor).
# Uso: source testes/ambiente.sh ; depois `parar_tudo` no fim.
RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SAIDA="${SAIDA:-$RAIZ/testes/saida}"
mkdir -p "$SAIDA"
export WINEPREFIX="${WINEPREFIX:-$HOME/.cache/vozlol-wine}"
export WINEDLLOVERRIDES="mscoree,mshtml="
export WINEDEBUG=-all
export DISPLAY=:77
XT="$RAIZ/ferramentas/xteste/target/release/xteste"
EX="$RAIZ/target/x86_64-pc-windows-gnu/release"
[ -x "$XT" ] || (cd "$RAIZ/ferramentas/xteste" && cargo build -q --release)
Xvfb :77 -screen 0 1280x800x24 -nolisten tcp >/dev/null 2>&1 &
XVFB_PID=$!
sleep 1
parar_tudo() {
  wineserver -k 2>/dev/null || true
  kill "$XVFB_PID" 2>/dev/null || true
}
trap parar_tudo EXIT
