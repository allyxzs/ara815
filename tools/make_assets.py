"""Gera assets/print.png e assets/demo.gif (820×460) com PIL.

Cena: tela de projeção com o slide da demo à esquerda, projetor de
carrossel (bandeja circular com molduras) e feixe de luz à direita.
O GIF gira a bandeja e avança os slides da demonstração.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parents[1]
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SERIF_R = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"

SLIDES = [
    ("O problema", ["Roteiro bom, slide lotado", "Texto demais, ideia de menos"], "0:14 · leve"),
    ("A regra da bandeja", ["Uma ideia por slide", "Até seis tópicos",
                            "Nota guarda o resto"], "0:15 · leve"),
    ("Tudo que já tentamos…", ["7 tópicos (limite 6)", "109 palavras na tela (limite 60)"],
     "0:13 · DENSO"),
    ("Tempo de fala", ["130 palavras por minuto", "Nota vira relógio do slide"], "0:15 · leve"),
    ("Fechamento", ["Roteiro cru entra, slide bonito sai", "Perguntas?"], "0:12 · leve"),
]


def fonte(caminho, tamanho):
    try:
        return ImageFont.truetype(caminho, tamanho)
    except OSError:
        return ImageFont.load_default()


def cena(quadro=0):
    atual = quadro % len(SLIDES)
    img = Image.new("RGB", (820, 460), (16, 14, 11))
    d = ImageDraw.Draw(img, "RGBA")
    d.text((36, 30), "ARA 815 · Apresentações", font=fonte(SERIF, 28), fill=(244, 236, 217))
    d.text((36, 66), "projetor carrossel — 127.0.0.1:8150 · 5 slides · fala 1:10",
           font=fonte(MONO, 13), fill=(185, 171, 143))
    # Tela de projeção
    d.rounded_rectangle([36, 102, 500, 402], 6, fill=(248, 242, 226), outline=(43, 38, 32), width=9)
    titulo, topicos, meta = SLIDES[atual]
    d.text((66, 128), f"SLIDE {atual + 1} / 5 · {meta}", font=fonte(MONO, 12), fill=(179, 58, 36))
    d.text((66, 152), titulo, font=fonte(SERIF, 32), fill=(33, 29, 24))
    y = 212
    for topico in topicos:
        d.ellipse([70, y + 9, 79, y + 18], fill=(179, 58, 36))
        d.text((92, y), topico, font=fonte(SERIF_R, 19), fill=(33, 29, 24))
        y += 40
    d.line([66, 356, 470, 356], fill=(179, 58, 36), width=3)
    d.text((66, 366), "Slides que respiram — nota do apresentador na bandeja",
           font=fonte(SERIF_R, 13), fill=(111, 98, 80))
    # Feixe de luz do projetor até a tela
    d.polygon([(500, 150), (500, 354), (612, 282), (612, 222)], fill=(255, 233, 184, 70))
    # Projetor com bandeja circular
    cx, cy, raio = 688, 252, 104
    d.rounded_rectangle([566, 132, 798, 420], 14, fill=(43, 38, 32), outline=(12, 10, 8), width=3)
    d.ellipse([cx - raio, cy - raio, cx + raio, cy + raio], fill=(46, 42, 36),
              outline=(12, 10, 8), width=4)
    d.ellipse([cx - 66, cy - 66, cx + 66, cy + 66], fill=(58, 53, 45))
    giro = atual * 2 * math.pi / len(SLIDES)
    for i in range(len(SLIDES)):
        ang = i * 2 * math.pi / len(SLIDES) - math.pi / 2 + giro
        x, y = cx + 80 * math.cos(ang), cy + 80 * math.sin(ang)
        fill = (232, 180, 164) if i == 2 else (244, 236, 217)
        outline = (224, 164, 88) if i == atual else (25, 22, 18)
        d.rounded_rectangle([x - 24, y - 17, x + 24, y + 17], 3, fill=fill,
                            outline=outline, width=4 if i == atual else 2)
        d.text((x - 4, y - 8), str(i + 1), font=fonte(MONO, 14), fill=(33, 29, 24))
    # Lente acesa no centro
    d.ellipse([cx - 30, cy - 30, cx + 30, cy + 30], fill=(224, 164, 88),
              outline=(138, 90, 29), width=3)
    d.ellipse([cx - 17, cy - 17, cx + 17, cy + 17], fill=(255, 243, 207))
    d.text((618, 386), f"slide {atual + 1} / 5", font=fonte(MONO, 14), fill=(224, 164, 88))
    return img.convert("RGB")


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena(1).save(assets / "print.png")
    quadros = [cena(q) for q in range(12)]
    quadros[0].save(assets / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=420, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820×460, 12 quadros)")


if __name__ == "__main__":
    main()
