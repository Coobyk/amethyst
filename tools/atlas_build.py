#!/usr/bin/env python3
"""Build a subpixel-phase label atlas from Inter via headless Chromium.

For each label (text, pixel size, weight, line-height) renders a grid of
17x17 phase offsets (0, .25, ... 4 px), screenshots it with
chrome-headless-shell, ink-trims every cell and writes atlas.json + PNGs.
"""
import json, os, subprocess, sys, tempfile

CHROME = os.environ.get("CHROME", "/tmp/chs/chrome-headless-shell-linux64/chrome-headless-shell")
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FONT = os.path.join(ROOT, "assets/fonts/Inter-Regular.ttf")
PHASES = [i / 4.0 for i in range(17)]
CELL_W, CELL_H = 360, 48

HTML = """<!doctype html><meta charset=utf-8>
<style>
@font-face{font-family:Inter;src:url(file://%(font)s);}
body{margin:0;background:#fff;font-family:Inter;-webkit-font-smoothing:antialiased}
.c{position:absolute;white-space:pre;color:#000;line-height:%(lh)s}
</style>
%(cells)s
"""

def build(label, size, weight=400, lh=1.5, out_dir="atlas"):
    os.makedirs(out_dir, exist_ok=True)
    cells = []
    for iy, py in enumerate(PHASES):
        for ix, px in enumerate(PHASES):
            x = ix * CELL_W + px
            y = iy * CELL_H + py
            cells.append(
                f'<div class=c style="left:{x}px;top:{y}px;font-size:{size}px;font-weight:{weight}">{label}</div>')
    html = HTML % {"font": FONT, "lh": lh, "cells": "\n".join(cells)}
    with tempfile.NamedTemporaryFile("w", suffix=".html", delete=False) as f:
        f.write(html)
        page = f.name
    png = os.path.join(out_dir, f"{label.replace(' ', '_')}_{size}.png")
    subprocess.run([CHROME, "--headless", "--no-sandbox", "--disable-dev-shm-usage", "--disable-gpu", "--hide-scrollbars",
                    f"--window-size={int(CELL_W * 17)},{int(CELL_H * 17)}",
                    f"--screenshot={png}", f"file://{page}"], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", png, "-f", "rawvideo",
                          "-pix_fmt", "gray", "-"], capture_output=True, check=True).stdout
    w = CELL_W * 17
    entries = []
    for iy, py in enumerate(PHASES):
        for ix, px in enumerate(PHASES):
            x0, y0 = ix * CELL_W, iy * CELL_H
            minx = miny = 10 ** 6
            maxx = maxy = -1
            for y in range(CELL_H):
                row = raw[(y0 + y) * w + x0:(y0 + y) * w + x0 + CELL_W]
                for x, v in enumerate(row):
                    if v < 128:
                        if x < minx: minx = x
                        if x > maxx: maxx = x
                        if y < miny: miny = y
                        if y > maxy: maxy = y
            if maxx >= 0:
                entries.append({"px": px, "py": py, "x": minx, "y": miny, "w": maxx - minx + 1, "h": maxy - miny + 1})
    return {"label": label, "size": size, "weight": weight, "line_height": lh, "png": os.path.basename(png), "phases": entries}

if __name__ == "__main__":
    labels = [("Welcome", 27.7, 700), ("Welcome to Amethyst", 25.0, 700),
              ("A fast, offline Markdown studio for your vault.", 17, 400)]
    out = [build(t, s, w) for t, s, w in labels]
    json.dump(out, open(os.path.join("atlas", "atlas.json"), "w"), indent=1)
    print("wrote atlas/atlas.json", sum(len(o["phases"]) for o in out), "phases")
