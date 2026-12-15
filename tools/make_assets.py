#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) — câmera de fole do ARA 907."""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
F = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
FM = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
L, A = 24, 18


def fonte(tam, mono=False):
    return ImageFont.truetype(FM if mono else F, tam)


def cena():
    px = []
    for y in range(A):
        for x in range(L):
            v = 30
            if 2 <= x <= 9 and 3 <= y <= 8:
                v = 210
            if (x - 17) ** 2 + (y - 6) ** 2 <= 9:
                v = 160
            if 18 <= x <= 20 and 13 <= y <= 15:
                v = 240
            px.append(v)
    return px


PX = cena()
HIST = [0, 346, 0, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 48, 0, 9]


def quadro(fase):
    img = Image.new("RGB", (820, 460), (15, 12, 9))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([30, 20, 790, 440], 16, fill=(36, 26, 16), outline=(18, 13, 8), width=4)
    d.rectangle([190, 36, 630, 92], fill=(23, 19, 15), outline=(201, 151, 63), width=2)
    d.text((410, 56), "ARA 907 · VISÃO COMPUTACIONAL", font=fonte(23), fill=(240, 197, 105), anchor="mm")
    d.text((410, 79), "processamento clássico — sem ML", font=fonte(13, True), fill=(201, 176, 120), anchor="mm")
    # sanfonas do fole
    for lado in (58, 712):
        for i in range(5):
            x = lado + i * 10
            d.rectangle([x, 120, x + 6, 400], fill=(70, 53, 31) if i % 2 else (25, 19, 16))
    # visor com a cena; limiar varre com a fase (revelação)
    limiar = int(20 + fase * 220)
    gx, gy, cel = 130, 118, 16
    d.rectangle([gx - 8, gy - 8, gx + L * cel + 8, gy + A * cel + 8], fill=(0, 0, 0), outline=(18, 13, 8), width=5)
    for y in range(A):
        for x in range(L):
            v = PX[y * L + x]
            if fase > 0.02:
                v = 255 if v >= limiar else 12
            d.rectangle([gx + x * cel, gy + y * cel, gx + x * cel + cel - 1, gy + y * cel + cel - 1],
                        fill=(v, v, v))
    # retícula de mira
    cx, cy = gx + L * cel // 2, gy + A * cel // 2
    d.line([cx, gy, cx, gy + A * cel], fill=(240, 197, 105), width=1)
    d.line([gx, cy, gx + L * cel, cy], fill=(240, 197, 105), width=1)
    d.ellipse([cx - 62, cy - 62, cx + 62, cy + 62], outline=(240, 197, 105), width=2)
    d.text((gx + L * cel // 2, 432 - 14), f"limiar {limiar} · 3 componentes (48/29/9 px)",
           font=fonte(15, True), fill=(232, 217, 176), anchor="mm")
    # histograma à direita
    hx, hy, hw, hh = 560, 150, 150, 220
    d.text((hx + hw // 2, 128), "histograma", font=fonte(16), fill=(240, 197, 105), anchor="mm")
    maximo = max(HIST)
    for i, h in enumerate(HIST):
        bh = h / maximo * hh
        cor = (217, 164, 65) if i * 16 >= 100 else (107, 90, 62)
        d.rectangle([hx + i * (hw // 16), hy + hh - bh, hx + i * (hw // 16) + 7, hy + hh], fill=cor)
    d.text((hx + hw // 2, hy + hh + 22), "Sobel máx 222", font=fonte(14, True),
           fill=(232, 217, 176), anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    quadro(0.36).save(os.path.join(RAIZ, "assets", "print.png"))  # limiar ~100
    quadros = [quadro(i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=200, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
