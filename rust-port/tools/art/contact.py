"""Contact sheets: every image at stage size on a mid blue, grouped by folder."""
import lib
from lib import *


def build(png):
    folders = {}
    for a in lib.ART:
        folders.setdefault(a["name"].split("/")[0], []).append(a)
    lib.ART, saved = [], lib.ART
    for folder, items in folders.items():
        x = y = 12
        row, body = 0, ""
        for a in items:
            k = min(1, 560 / a["w"], 420 / a["h"])
            w, h = a["w"] * k, a["h"] * k
            if x + w > 948:
                x, y, row = 12, y + row + 30, 0
            body += el("image", x=x, y=y, width=w, height=h, href=f"{png}/{a['name']}.png")
            body += text(x, y + h + 12, a["name"].split("/")[1], 8.5, "#0b2438")
            x, row = x + max(w, 62) + 12, max(row, h)
        height = y + row + 24
        lib.art(f"sheet-{folder}", 960, height, rect(0, 0, 960, height, "#8fb9d1") + body)
    out, lib.ART = lib.ART, saved
    return out
