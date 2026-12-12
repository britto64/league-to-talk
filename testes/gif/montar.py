"""Monta um GIF a partir dos quadros do `xteste gravar` e de um registro de eventos.

Uso: python3 -I montar.py quadros/ eventos.txt saida.gif [escala] [--sem-faixa]

eventos.txt: uma linha por evento, "ms tipo texto", com ms desde 1970:
  1700000000000 legenda Liga e desliga
  1700000000500 tecla_desce Mouse 4
  1700000000800 tecla_sobe Mouse 4
A faixa de baixo mostra a legenda atual (esquerda) e a tecla (direita), acesa
enquanto está apertada.
"""
import os, subprocess, sys, tempfile
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FONTE = os.path.join(RAIZ, "assets", "fontes", "Geist-SemiBold.ttf")
FONTE_N = os.path.join(RAIZ, "assets", "fontes", "Geist-Regular.ttf")
ROXO, ESCURO, CHIP, BRANCO, FUNDO = (0xBE, 0x80, 0xED), (0x3A, 0x3A, 0x3A), (0x4C, 0x4C, 0x4C), (255, 255, 255), (0xF8, 0xF8, 0xF8)

def main():
    pasta, eventos, saida = sys.argv[1], sys.argv[2], sys.argv[3]
    escala = float(sys.argv[4]) if len(sys.argv) > 4 and not sys.argv[4].startswith("--") else 1.0
    com_faixa = "--sem-faixa" not in sys.argv
    quadros = sorted((int(f[:-4]), f) for f in os.listdir(pasta) if f.endswith(".png"))
    evs = []
    for linha in open(eventos, encoding="utf-8"):
        p = linha.rstrip("\n").split(" ", 2)
        if len(p) >= 2:
            evs.append((int(p[0]), p[1], p[2] if len(p) > 2 else ""))
    evs.sort()
    tmp = tempfile.mkdtemp(dir=os.path.dirname(os.path.abspath(saida)))
    lista = []
    f_leg = ImageFont.truetype(FONTE, 22)
    f_tec = ImageFont.truetype(FONTE, 18)
    for i, (ms, nome) in enumerate(quadros):
        im = Image.open(os.path.join(pasta, nome)).convert("RGB")
        if escala != 1.0:
            im = im.resize((round(im.width * escala), round(im.height * escala)), Image.LANCZOS)
        if com_faixa:
            legenda, tecla, apertada = "", "", False
            for t, tipo, txt in evs:
                if t > ms:
                    break
                if tipo == "legenda":
                    legenda = txt
                elif tipo == "tecla_desce":
                    tecla, apertada = txt, True
                elif tipo == "tecla_sobe":
                    tecla, apertada = txt, False
                elif tipo == "tecla":
                    tecla = txt
            h = 64
            novo = Image.new("RGB", (im.width, im.height + h), FUNDO)
            novo.paste(im, (0, 0))
            d = ImageDraw.Draw(novo)
            d.rounded_rectangle((12, im.height + 8, im.width - 12, im.height + h - 8), radius=24, fill=ESCURO)
            d.text((34, im.height + h // 2), legenda, font=f_leg, fill=BRANCO, anchor="lm")
            if tecla:
                larg = d.textlength(tecla, font=f_tec) + 40
                x1 = im.width - 26
                x0 = x1 - larg
                y0, y1 = im.height + 17, im.height + h - 17
                d.rounded_rectangle((x0, y0 + 3, x1, y1 + 3), radius=10, fill=(0x26, 0x26, 0x26))
                d.rounded_rectangle((x0, y0, x1, y1), radius=10, fill=ROXO if apertada else CHIP)
                d.text(((x0 + x1) / 2, (y0 + y1) / 2), tecla, font=f_tec, fill=(0x1C, 0x1C, 0x1C) if apertada else BRANCO, anchor="mm")
            im = novo
        destino = os.path.join(tmp, f"{i:05d}.png")
        im.save(destino)
        prox = quadros[i + 1][0] if i + 1 < len(quadros) else ms + 100
        lista.append((destino, max(prox - ms, 20) / 1000))
    with open(os.path.join(tmp, "lista.txt"), "w") as f:
        for caminho, dur in lista:
            f.write(f"file '{caminho}'\nduration {dur:.3f}\n")
        f.write(f"file '{lista[-1][0]}'\n")
    filtro = "split[a][b];[a]palettegen=max_colors=160:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle"
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i", os.path.join(tmp, "lista.txt"),
                    "-vf", f"fps=12,{filtro}", "-loop", "0", saida], check=True)
    for f in os.listdir(tmp):
        os.remove(os.path.join(tmp, f))
    os.rmdir(tmp)
    print(f"{saida}: {len(quadros)} quadros, {os.path.getsize(saida) / 1e6:.1f} MB")

main()
