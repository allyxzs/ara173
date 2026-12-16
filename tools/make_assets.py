#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif com PIL, refletindo a UI escura
real do agente (vidro, neon, cartão-herói). Uso: python3 tools/make_assets.py"""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 1100, 640
BG = (28,7,20); ACENTO = (236,72,153); ACENTO2 = (249,168,212)
TITULO = 'ARA 173 · Atendimento Humanizado'; SUB = 'acolhimento, clareza e resolução · 127.0.0.1:1730'; HEROI = 'conversa'
GRANDE = '100'; ROTULO_GRANDE = 'resposta ao cliente irritado'
CARTOES = ['acolhimento', 'clareza', 'resolução']; PILULAS = ['Conversa', 'Fila']


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        caminho = pasta + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def vidro(dr, caixa, raio=24):
    dr.rounded_rectangle(caixa, raio, fill=(255, 255, 255, 18), outline=ACENTO + (90,), width=2)


def cena(t):
    """t de 0..1 anima a barra/marcador do herói."""
    img = Image.new("RGB", (L, A), BG)
    dr = ImageDraw.Draw(img, "RGBA")
    # brilho radial aproximado no canto
    for r in range(420, 0, -28):
        dr.ellipse([L - r, -r // 2, L + r // 3, r], fill=ACENTO + (7,))
    dr.text((44, 34), TITULO, font=fonte(38, True), fill=(245, 248, 255))
    dr.text((46, 84), SUB, font=fonte(19), fill=ACENTO)
    x = 44
    for p in PILULAS:
        w = 30 + len(p) * 11
        dr.rounded_rectangle([x, 122, x + w, 158], 18, fill=(255, 255, 255, 16), outline=ACENTO + (110,), width=2)
        dr.text((x + 15, 130), p, font=fonte(16, True), fill=(235, 242, 255))
        x += w + 14
    # cartão-herói de vidro
    vidro(dr, [44, 182, 760, 560], 28)
    if HEROI == "sbi":
        for i, (letra, rot) in enumerate([("S", "Situação"), ("B", "Comportamento"), ("I", "Impacto")]):
            cx = 70 + i * 228
            vidro(dr, [cx, 214, cx + 208, 400], 18)
            dr.ellipse([cx + 18, 232, cx + 74, 288], fill=ACENTO)
            dr.text((cx + 36, 242), letra, font=fonte(30, True), fill=(8, 12, 20))
            dr.text((cx + 18, 306), rot, font=fonte(20, True), fill=(240, 246, 255))
            for j in range(3):
                dr.rounded_rectangle([cx + 18, 342 + j * 18, cx + 180 - j * 34, 352 + j * 18], 5, fill=(255, 255, 255, 60))
        dr.rounded_rectangle([70, 428, 734, 470], 14, fill=(0, 0, 0, 90))
        dr.rectangle([70, 428, 76, 470], fill=ACENTO)
        dr.text((92, 439), "“Meu pedido: citar a fonte em cada número…”", font=fonte(16), fill=(235, 242, 255))
    elif HEROI == "mesa":
        # mesa oval + cartões de interesse dos dois lados + zona de acordo
        dr.ellipse([150, 300, 660, 520], fill=(255, 255, 255, 14), outline=ACENTO + (160,), width=3)
        dr.ellipse([300, 370, 510, 470], fill=ACENTO + (46,), outline=ACENTO, width=2)
        dr.text((338, 398), "ZONA DE", font=fonte(21, True), fill=(240, 255, 240))
        dr.text((342, 426), "ACORDO", font=fonte(21, True), fill=(240, 255, 240))
        for i, rot in enumerate(CARTOES[:3]):
            cy = 214 + i * 86
            vidro(dr, [70, cy, 300, cy + 68], 16)
            dr.text((88, cy + 12), rot, font=fonte(17, True), fill=(240, 250, 240))
            dr.rounded_rectangle([88, cy + 42, 88 + int(170 * (0.4 + 0.6 * t)), cy + 54], 6, fill=ACENTO)
        for i, rot in enumerate(CARTOES[3:6]):
            cy = 214 + i * 86
            vidro(dr, [520, cy, 734, cy + 68], 16)
            dr.text((538, cy + 12), rot, font=fonte(17, True), fill=(240, 250, 240))
            dr.rounded_rectangle([538, cy + 42, 538 + int(150 * (0.4 + 0.6 * t)), cy + 54], 6, fill=ACENTO2)
        # marcador da proposta deslizando
        mx = 200 + int(400 * t)
        dr.line([(mx, 520), (mx, 552)], fill=ACENTO, width=4)
        dr.ellipse([mx - 11, 506, mx + 11, 528], fill=ACENTO)
    elif HEROI == "funil":
        larguras = [620, 500, 380, 260]
        for i, (w, rot) in enumerate(zip(larguras, CARTOES)):
            cx = 402 - w // 2; cy = 212 + i * 82
            cor = tuple(int(c * (1 - i * 0.13)) for c in ACENTO)
            dr.polygon([(cx, cy), (cx + w, cy), (cx + w - 46, cy + 66), (cx + 46, cy + 66)],
                       fill=cor + (190,), outline=ACENTO2, width=2)
            dr.text((cx + 66, cy + 20), rot, font=fonte(20, True), fill=(20, 14, 4))
        # gota de confiança descendo pelo funil
        gy = 212 + int(300 * t)
        dr.ellipse([390, gy, 414, gy + 24], fill=(255, 255, 255))
    else:  # conversa
        bolhas = [(70, 214, 470, "Cliente: “isso é um absurdo!”", False),
                  (300, 320, 734, "Você: “entendo; vou resolver agora…”", True),
                  (70, 426, 470, "Cliente: “tá… e qual é o prazo?”", False)]
        for (x0, y0, x1, txt, minha) in bolhas:
            cor = ACENTO + (70,) if minha else (255, 255, 255, 26)
            dr.rounded_rectangle([x0, y0, x1, y0 + 84], 22, fill=cor, outline=ACENTO + (120,), width=2)
            dr.text((x0 + 20, y0 + 16), txt[:44], font=fonte(17, True), fill=(252, 244, 248))
            if len(txt) > 44:
                dr.text((x0 + 20, y0 + 44), txt[44:], font=fonte(17), fill=(252, 244, 248))
        # medidor de acolhimento
        dr.rounded_rectangle([70, 528, 734, 546], 9, fill=(255, 255, 255, 30))
        dr.rounded_rectangle([70, 528, 70 + int(664 * t), 546], 9, fill=ACENTO)
    # barra de progresso do herói (sbi) / rodapé
    if HEROI == "sbi":
        dr.rounded_rectangle([70, 500, 734, 520], 10, fill=(255, 255, 255, 28))
        dr.rounded_rectangle([70, 500, 70 + int(664 * t), 520], 10, fill=ACENTO)
    # cartão do número grande
    vidro(dr, [788, 182, 1056, 560], 28)
    dr.text((824, 240), GRANDE, font=fonte(92, True), fill=ACENTO)
    dr.text((826, 352), ROTULO_GRANDE, font=fonte(16), fill=(235, 242, 255))
    for i, rot in enumerate(CARTOES[:3] if HEROI != "mesa" else CARTOES[:3]):
        cy = 404 + i * 48
        dr.ellipse([826, cy + 4, 842, cy + 20], fill=ACENTO2)
        dr.text((854, cy), rot, font=fonte(17), fill=(220, 230, 245))
    dr.text((46, 592), "local e privado · nada sai da máquina", font=fonte(16), fill=(180, 195, 215))
    return img.convert("RGB")


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0.92).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(0.12 + 0.8 * i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados (1100x640, 12 quadros)")


if __name__ == "__main__":
    main()
