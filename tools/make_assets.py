#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Mirrors the real UI: dark premium dashboard, lime spirit-level tube with a
bubble drifting off centre, plumb line, desk/chair side diagram.
Demo numbers: worst station 64.2, mean 82.7, best 100.0.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LIME = (163, 230, 53)
LIME_LIGHT = (190, 242, 100)
INK = (247, 254, 231)


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    p = f"/usr/share/fonts/truetype/dejavu/{name}"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 13, 4))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(7 + int(8 * y / H), 13 + int(16 * y / H), 4 + int(6 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=LIME + (46,))
    d.ellipse([840, 430, 1380, 920], fill=(101, 163, 13, 42))
    # top pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255, 255, 255, 16), outline=LIME_LIGHT + (90,))
    d.text((72, 50), "ARA 1131 · Posture Guide", font=font(26, True), fill=INK)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=LIME if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(26, 46, 5) if i == 0 else (220, 245, 200))
    d.text((52, 116), "Spirit level for your desk", font=font(32, True), fill=INK)
    # hero panel
    d.rounded_rectangle([48, 172, 720, 694], 32, fill=(255, 255, 255, 14), outline=LIME_LIGHT + (80,), width=2)
    score = 64.2 + 20.0 * t
    d.text((84, 196), f"{score:.1f}", font=font(92, True), fill=LIME_LIGHT)
    d.text((330, 252), "/ 100 · fair", font=font(30, True), fill=INK)
    d.text((84, 300), "Laptop on kitchen table", font=font(24), fill=(217, 249, 157))
    # spirit-level tube: bubble drifts right, settles toward centre as t grows
    tx0, ty0, tx1, ty1 = 84, 356, 684, 436
    d.rounded_rectangle([tx0, ty0, tx1, ty1], 40, fill=LIME + (52,), outline=LIME_LIGHT + (200,), width=3)
    cx = (tx0 + tx1) // 2
    for dx in (-52, 52):
        d.line([(cx + dx, ty0 + 8), (cx + dx, ty1 - 8)], fill=INK + (220,), width=4)
    bx = cx + int(150 * (1 - t))
    d.ellipse([bx - 52, ty0 + 12, bx + 52, ty1 - 12], fill=(217, 249, 157), outline=(255, 255, 255), width=3)
    d.ellipse([bx - 30, ty0 + 18, bx - 2, ty0 + 36], fill=(255, 255, 255, 200))
    # desk / chair diagram + plumb line
    base_y = 646
    d.line([(84, base_y), (684, base_y)], fill=(101, 163, 13), width=5)
    ang = math.radians(10 * (1 - t))
    px, py = 600, 470
    bob_x, bob_y = px + int(120 * math.sin(ang)), py + int(120 * math.cos(ang))
    for i in range(0, 120, 12):
        x1 = px + int(i * math.sin(ang)); y1 = py + int(i * math.cos(ang))
        x2 = px + int((i + 6) * math.sin(ang)); y2 = py + int((i + 6) * math.cos(ang))
        d.line([(x1, y1), (x2, y2)], fill=LIME_LIGHT, width=3)
    d.polygon([(bob_x, bob_y), (bob_x + 16, bob_y + 30), (bob_x - 16, bob_y + 30)], fill=LIME)
    d.ellipse([bob_x - 16, bob_y + 18, bob_x + 16, bob_y + 50], fill=LIME)
    # screen + desk
    d.rounded_rectangle([470, 478, 486, 566], 6, fill=LIME_LIGHT)
    d.rounded_rectangle([448, 564, 510, 576], 5, fill=(101, 163, 13))
    d.rounded_rectangle([330, 584, 560, 598], 6, fill=(217, 249, 157))
    d.rectangle([532, 598, 546, base_y], fill=(101, 163, 13))
    # seated figure
    d.ellipse([238, 478, 292, 532], outline=INK, width=8)
    d.line([(262, 532), (252, 600), (330, 600)], fill=INK, width=10, joint="curve")
    d.line([(258, 552), (310, 586), (400, 584)], fill=LIME_LIGHT, width=9, joint="curve")
    d.line([(330, 600), (336, 640), (392, 640)], fill=INK, width=10, joint="curve")
    d.line([(226, 536), (218, 622), (316, 622)], fill=(101, 163, 13), width=11, joint="curve")
    d.line([(218, 622), (218, base_y)], fill=(101, 163, 13), width=9)
    # side cards
    cards = [("WORST STATION", "64.2"), ("MEAN SCORE", "82.7"), ("BEST STATION", "100.0")]
    for i, (lab, val) in enumerate(cards):
        y = 172 + i * 140
        d.rounded_rectangle([752, y, 1152, y + 120], 28, fill=(255, 255, 255, 16), outline=LIME_LIGHT + (70,))
        d.text((784, y + 20), lab, font=font(19, True), fill=LIME)
        d.text((784, y + 52), val, font=font(44, True), fill=INK)
    d.rounded_rectangle([752, 592, 1152, 694], 28, fill=(250, 204, 21, 26), outline=(250, 204, 21, 140))
    d.text((784, 614), "General guidance only —", font=font(21, True), fill=(254, 249, 195))
    d.text((784, 644), "not medical advice.", font=font(21, True), fill=(254, 249, 195))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
