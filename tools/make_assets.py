#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic): multi-leg route map."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f87171"; TITLE = "Adventure Race Planner"; SUB = "Trek, bike, paddle — one team, one clock."; N = "1747"
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
A = rgb(ACCENT); BG = (22, 7, 9); CARD = (46, 13, 18); TXT = (255, 241, 242); MUT = (232, 167, 174)
def font(s, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, s) if os.path.exists(p) else ImageFont.load_default()
def base(d, W, H):
    for i in range(28):
        d.ellipse([W-420+i*6, -260+i*4, W+80-i*2, 240-i*2], fill=A+(7,))
    d.rounded_rectangle([48, 44, W-48, H-44], 32, fill=CARD+(235,), outline=A+(120,), width=2)
    d.text((88, 80), f"ARA {N}", font=font(26, True), fill=A)
    d.text((88, 118), TITLE, font=font(44, True), fill=TXT)
    d.text((88, 182), SUB, font=font(24), fill=MUT)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = W-330+i*78; d.rounded_rectangle([x, 78, x+62, 118], 20, fill=A+(255,) if i == 0 else CARD+(255,))
        d.text((x+16, 87), lab, font=font(20, True), fill=BG if i == 0 else TXT)
def metrics(d, W, items):
    for i, (lab, val) in enumerate(items):
        x = 88+i*348; d.rounded_rectangle([x, 612, x+316, 690], 20, fill=BG+(255,), outline=A+(90,))
        d.text((x+22, 626), lab, font=font(19), fill=MUT); d.text((x+22, 650), val, font=font(32, True), fill=TXT)
def frame(t=1.0):
    W, H = 1200, 750; im = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(im, "RGBA")
    base(d, W, H)
    pts = [(120,520),(260,420),(400,470),(540,350),(680,400),(820,300),(950,345),(1070,270)]
    cols = [(248,113,113),(251,191,36),(56,189,248)]
    bounds = [0, 2, 5, 7]
    for i in range(3):
        d.line(pts[bounds[i]:bounds[i+1]+1], fill=cols[i]+(255,), width=13, joint="curve")
        mx, my = pts[(bounds[i]+bounds[i+1])//2]
        d.text((mx-40, my-52), ["trek 24 km","bike 62 km","paddle 18 km"][i], font=font(21, True), fill=cols[i])
    for p in pts:
        d.ellipse([p[0]-9,p[1]-9,p[0]+9,p[1]+9], fill=TXT+(255,), outline=A+(255,), width=3)
    for j in (2,5):
        x,y = pts[j]; d.rounded_rectangle([x-4,y-46,x+44,y-16], 6, fill=A+(255,))
        d.text((x+6,y-42), "TA", font=font(19, True), fill=BG)
    # moving team dot along the route
    total = sum(math.dist(pts[i],pts[i+1]) for i in range(len(pts)-1)); want = total*t; acc=0
    for i in range(len(pts)-1):
        seg = math.dist(pts[i],pts[i+1])
        if acc+seg >= want:
            f = (want-acc)/seg if seg else 0
            x = pts[i][0]+f*(pts[i+1][0]-pts[i][0]); y = pts[i][1]+f*(pts[i+1][1]-pts[i][1]); break
        acc += seg
    else:
        x,y = pts[-1]
    d.ellipse([x-17,y-17,x+17,y+17], fill=(255,255,255,255), outline=A+(255,), width=5)
    metrics(d, W, [("Total time","10:49"),("Distance","104 km"),("Buffer","1:11")])
    return im

if __name__ == "__main__":
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(0.08+0.92*i/13) for i in range(14)] + [frame(1.0)]*4
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
