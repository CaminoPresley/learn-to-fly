#!/usr/bin/env python3
"""Draws every SVG in `svg/`, renders them to `assets/art/` and writes `assets/art/index.json`.

    tools/art/build.py              rebuild everything
    tools/art/build.py --sheets D   also write contact sheets and composed screens to folder D
    tools/art/build.py --only sea   rebuild only names starting with "sea"; leaves index.json alone
"""
import argparse
import importlib
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True

import lib

MODULES = ["world", "logo", "ui", "story"]


# The author's pack: 1024 px squares with the drawing at `crop`. Sizes in stage pixels are estimates
# from the line weights and the rockets' flares, which were rendered at stage size; the shop icons
# and stage previews follow from the layout.
PACK = {
    "player/penguin": ((178, 96, 668, 832), (45, 56), "Player, upright; turn by flight angle + 90"),
    "player/harness": ((96, 97, 832, 829), (44, 44), "Straps from glider 2 up, over the penguin"),
    "gliders/glider-level-2": ((444, 96, 135, 832), (17, 104), "Edge-on glider on the penguin's back"),
    "gliders/glider-level-3": ((439, 96, 146, 832), (18.2, 104), "Edge-on glider on the penguin's back"),
    "gliders/glider-level-4": ((392, 96, 240, 832), (30, 104), "Edge-on glider on the penguin's back"),
    "rockets/rocket-level-2": ((396, 96, 232, 832), (15, 54), "Rocket on the back, nose up"),
    "rockets/rocket-level-3": ((345, 96, 334, 832), (21.7, 54), "Rocket on the back, nose up"),
    "rockets/rocket-level-4": ((317, 96, 389, 832), (31, 66), "Rocket on the back, nose up"),
    **{f"rocket-flares/rocket-flare-level-{i}": (c, s, "Coarse at this scale; effects/jet-* are sharp and move") for i, c, s in (
        (2, (183, 96, 657, 832), (15, 19)), (3, (131, 96, 761, 832), (22, 24)), (4, (111, 96, 801, 832), (26, 27)))},
    **{f"hud/fuel-meter-{k}": ((462, 96, 99, 832), (5.2, 44), "hud/fuel-meter has every step") for k in ("full", "half", "empty")},
    **{f"ramps/ramp-{f}-ft": ((x, 96, w, 832), (w * 2.875, 2392), "2.875 stage px per image px, so soft; ramps/slope is the sharp version")
       for f, x, w in ((5, 468, 88), (10, 425, 174), (20, 372, 279), (35, 311, 401), (50, 163, 697))},
    "shop/shop-board": ((280, 201, 648, 622), (511, 490), "Has a hint line baked in; shop/board does not"),
    "ending/iceberg": ((273, 96, 478, 832), (276, 480), "Iceberg already cracked; outro/iceberg-* are whole and split"),
    **{f"ending/iceberg-debris-{i}": (c, s, "Flying ice, thrown at 30-110% size") for i, c, s in (
        (1, (252, 96, 519, 832), (30, 48)), (2, (96, 115, 832, 794), (48, 46)), (3, (96, 191, 832, 641), (48, 37)),
        (4, (96, 155, 832, 714), (26, 22)), (5, (175, 96, 673, 832), (20, 25)))},
    **{f"achievement-icons/{k}-{v}": ((96, 257, 832, 509), (50, 30.6), "Achievement icon, " + v)
       for k in ("distance", "altitude", "speed", "duration") for v in ("pending", "earned")},
    **{f"shop-icons/{n}": (c, (62, 62), "Shop card icon; fit inside 62 x 62, keeping its shape") for n, c in (
        ("glider-level-2", (96, 100, 832, 823)), ("glider-level-3", (96, 96, 832, 832)), ("glider-level-4", (96, 111, 832, 801)),
        ("rocket-level-2", (96, 96, 831, 832)), ("rocket-level-3", (96, 96, 832, 832)), ("rocket-level-4", (97, 96, 830, 832)))},
    **{f"stage-select/ramp-{f}-ft": ((96, 261 if f == 50 else 264, 832, 496), (640, 381.5), "Stage preview, placed at (0, 98.5)")
       for f in (5, 10, 20, 35, 50)},
}


# Pieces of the player around the centre of the upright penguin, back to front, as in the composed
# screens. The source does not record these positions, so they were judged by eye.
RIG = {
    "flare": "nozzle at (-24, half the rocket's height - 4)", "rocket": "centre at (-24, -2)",
    "penguin": "centre at (0, 0)", "harness": "top left at (-21, -15)", "glider": "top left at (-34, -52)",
}


def index():
    """One line per image, so changes are easy to read in a diff."""
    rows = []
    for a in lib.ART:
        skip = ("name", "w", "h", "svg", "frames", "use")
        size = a["frames"]["size"] if "frames" in a else [a["w"], a["h"]]
        row = {"path": f"art/{a['name']}.png", "size": size, **{k: v for k, v in a.items() if k not in skip}}
        if "frames" in a:
            row["frames"] = {k: v for k, v in a["frames"].items() if k != "size"}
        rows.append({**row, "use": a["use"]})
    for name, (crop, size, use) in PACK.items():
        rows.append({"path": f"art/{name}.png", "pack": True, "crop": crop, "size": size, "use": use})
    notes = {
        "size": "One frame in Flash stage pixels. PNGs are twice that, except the pack's",
        "anchor": "Registration point from the top left of the frame, in stage pixels",
        "place": "Suggested position of the anchor on the 640 x 480 stage",
        "slots": "Text the game writes: baseline position inside the image, with font size, colour and alignment",
        "frames": "Grid of frames, left to right and then down; fps 0 means the game picks the frame",
        "crop": "Pack images only: x, y, w, h of the drawing inside the 1024 px square",
    }
    head = json.dumps({"scale": 2, "notes": notes, "fonts": FONTS, "player_rig": RIG}, indent=1)[:-2]
    return head + ',\n "images": [\n' + ",\n".join("  " + json.dumps(r) for r in rows) + "\n ]\n}\n"


FONTS = {"Archivo Black": "fonts/ArchivoBlack-Regular.ttf", "Gloria Hallelujah": "fonts/GloriaHallelujah.ttf",
         "Share Tech Mono": "fonts/ShareTechMono-Regular.ttf", "Old Standard TT": "fonts/OldStandard-Bold.ttf"}


def render(out, svg, names):
    if not names:
        return
    subprocess.run(
        ["cargo", "run", "--quiet", "--release", "--manifest-path", HERE / "render/Cargo.toml",
         "--target-dir", ROOT / "target/art", "--", out, svg, ROOT / "assets/fonts", HERE / "fonts", "--",
         *names], check=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only")
    ap.add_argument("--sheets", type=Path)
    args = ap.parse_args()
    for m in MODULES:
        importlib.import_module(m).build()
    names = []
    for a in lib.ART:
        if args.only and not a["name"].startswith(args.only):
            continue
        f = HERE / "svg" / (a["name"] + ".svg")
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(a["svg"])
        names.append(a["name"] + ".svg")
    render(ROOT / "assets/art", HERE / "svg", names)
    if not args.only:
        (ROOT / "assets/art/index.json").write_text(index())
    if args.sheets:
        import contact
        import mocks

        out = args.sheets.resolve()
        out.mkdir(parents=True, exist_ok=True)
        screens = contact.build(str(ROOT / "assets/art")) + mocks.build(str(ROOT / "assets/art"))
        for a in screens:
            (out / (a["name"] + ".svg")).write_text(a["svg"])
        render(out, out, [a["name"] + ".svg" for a in screens])


main()
