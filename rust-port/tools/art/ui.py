"""Panels, gauges, menus and buttons."""
import math
import random

from lib import *

BLUE = ("#6cc7f2", "#1f7fc4", "#0f4f86")
GREY = ("#d3dde4", "#8796a3", "#46545f")
GREEN = ("#8fe07f", "#2f9a35", "#17601c")
RED = ("#f59a8f", "#cc2a1f", "#7d120b")
WOOD, WOOD_LIGHT, WOOD_DARK, WOOD_LINE = "#b9824a", "#cf9b62", "#8f5f30", "#4b2f16"


def slot(x, y, size, font=UI, color="#ffffff", align="left"):
    """Where the game writes a value: baseline position inside the image."""
    return {"at": [x, y], "size": size, "font": font, "color": color, "align": align}


def pack(name, x, y, w, h, crop, **kw):
    """One of the pack's renders, cropped to its drawing (`crop` as x, y, w, h of 1024)."""
    k = min(w / crop[2], h / crop[3])
    ox, oy = x + (w - crop[2] * k) / 2, y + (h - crop[3] * k) / 2
    # svg/<folder>/<file>.svg is four folders below rust-port.
    href = f"../../../../assets/art/{name}.png"
    return el("image", x=ox - crop[0] * k, y=oy - crop[1] * k, width=1024 * k, height=1024 * k, href=href, **kw)


ICON = {  # crops from the pack
    "distance": (96, 257, 832, 509), "altitude": (96, 257, 832, 509),
    "speed": (96, 257, 832, 509), "duration": (96, 257, 832, 509),
    "glider-level-2": (96, 100, 832, 823), "glider-level-3": (96, 96, 832, 832), "glider-level-4": (96, 111, 832, 801),
    "rocket-level-2": (96, 96, 831, 832), "rocket-level-3": (96, 96, 832, 832), "rocket-level-4": (97, 96, 830, 832),
}


def cap(x, y, w, seed, thick=9, **kw):
    """Snow settled along a straight top edge, rounded off at both ends."""
    up, down = snow_edges(w, seed, **{**dict(thick=thick, grain=9, icicles=0.14, bump=2.5, long=thick * 1.3), **kw})
    top = [(x + s, y - 3.5 - o) for s, o in up[1:-1]]
    low = [(x + s, y + o) for s, o in down[1:-1]]
    pts = [(x - 4, y + 1), (x + 3, y - 4)] + top + [(x + w - 3, y - 4), (x + w + 4, y + 1), (x + w - 1, y + thick * 0.7)]
    pts += low[::-1] + [(x + 1, y + thick * 0.7)]
    fill = lin((0, "#fff"), (0.6, "#fbfcfd"), (1, "#d8dee2"), a=(0, y - 5), b=(0, y + thick * 1.7), user=True)
    return path(smooth(pts, True), fill, stroke="#8d979e", stroke_width=0.9)


def wood(x, y, w, h, planks, seed, nails=True):
    """Boards nailed side by side, with uneven ends."""
    rnd = random.Random(seed)
    out, ph = "", h / planks
    for i in range(planks):
        a, b = rnd.uniform(-3, 3), rnd.uniform(-3, 3)
        y0, y1 = y + i * ph, y + (i + 1) * ph
        d = f"M{x + a} {y0 + 0.6}L{x + w + b} {y0 + rnd.uniform(0, 1)}L{x + w + b + rnd.uniform(-2, 2)} {y1 - 0.6}L{x + a + rnd.uniform(-2, 2)} {y1 - rnd.uniform(0, 1)}Z"
        out += path(d, rnd.choice([WOOD, "#b37c45", "#c08a51"]), stroke=WOOD_LINE, stroke_width=1.8, stroke_linejoin="round")
        out += line(x + a + 3, y0 + 2.6, x + w + b - 3, y0 + 2.6, WOOD_LIGHT, 1.6, opacity=0.8)
        for _ in range(max(2, int(w / 80))):
            gx, gy, gw = x + rnd.uniform(8, w - 60), y0 + rnd.uniform(0.3, 0.85) * ph, rnd.uniform(24, 70)
            out += path(f"M{gx} {gy}q{gw / 2} {rnd.uniform(-3, 3)} {gw} 0", stroke=WOOD_DARK, stroke_width=1, stroke_linecap="round", opacity=0.55)
        if nails:
            for nx in (x + 7, x + w - 7):
                out += circ(nx, (y0 + y1) / 2, 1.9, "#565c61", stroke="#2b2f32", stroke_width=0.7)
    return out


def keycap(x, y, glyph, w=26, lit=False):
    face = "#fff3b0" if lit else "#ffffff"
    out = rect(x, y + 2.5, w, 26, "#8a98a3", r=5, stroke="#26333d", stroke_width=1.6)
    out += rect(x, y, w, 25, "#dfe7ec", r=5, stroke="#26333d", stroke_width=1.6)
    out += rect(x + 3, y + 2, w - 6, 18.5, face, r=3.5)
    cx, cy = x + w / 2, y + 11.5
    if glyph in ("left", "right"):
        f = -1 if glyph == "left" else 1
        out += path(f"M{cx - 6 * f} {cy}H{cx + 2 * f}M{cx + 1 * f} {cy - 4.6}L{cx + 6.5 * f} {cy}L{cx + 1 * f} {cy + 4.6}Z", "#26333d",
                    stroke="#26333d", stroke_width=2.4, stroke_linejoin="round")
    else:
        out += text(cx, cy + 4.6, glyph, 12.5, "#26333d", anchor="middle")
    return out


# ---- flight instruments -----------------------------------------------------


def dial(cx, cy, r, top, step, major, a0=-130, a1=130, color="#222", font=UI, size=8, red=None, width=1.4):
    """Tick marks and figures from 0 to `top` over a sweep in degrees from straight up."""
    out = ""
    if red:
        p = lambda v, q: (cx + math.sin(math.radians(a0 + (a1 - a0) * v / top)) * q, cy - math.cos(math.radians(a0 + (a1 - a0) * v / top)) * q)
        (x0, y0), (x1, y1) = p(red[0], r - 2.5), p(red[1], r - 2.5)
        out += path(f"M{x0:.2f} {y0:.2f}A{r - 2.5} {r - 2.5} 0 0 1 {x1:.2f} {y1:.2f}", stroke="#d8281c", stroke_width=4)
    v = 0
    while v <= top + 0.01:
        a = math.radians(a0 + (a1 - a0) * v / top)
        big = v % major == 0
        q = r - (7 if big else 4)
        out += line(cx + math.sin(a) * r, cy - math.cos(a) * r, cx + math.sin(a) * q, cy - math.cos(a) * q, color,
                    width if big else width * 0.6, "butt")
        if big:
            t = r - 7 - size * 0.95
            out += text(cx + math.sin(a) * t, cy - math.cos(a) * t + size * 0.36, v, size, color, font, "middle")
        v += step
    return out


def needle(length, tail, w, fill, edge):
    """Points straight up from its hub at the centre of a square image."""
    size = 2 * length + 6
    c = size / 2
    d = f"M{c} {c - length}L{c + w} {c - length * 0.18}L{c + w * 0.8} {c + tail}H{c - w * 0.8}L{c - w} {c - length * 0.18}Z"
    return size, path(d, fill, stroke=edge, stroke_width=0.9, stroke_linejoin="round")


def hud():
    # Glider 2: figures scrawled on cardboard and taped to a plank.
    w, h = 206, 112
    body = wood(6, 8, 194, 98, 3, 12)
    for cx, name in ((55, "mph"), (151, "feet")):
        body += circ(cx + 1, 58, 45, "#3b2613", opacity=0.35)
        body += path(smooth([(cx + (44 + random.Random(cx + i).uniform(-1.4, 1.4)) * math.cos(i * math.tau / 15),
                              56.5 + (44 + random.Random(cx + i).uniform(-1.4, 1.4)) * math.sin(i * math.tau / 15)) for i in range(15)], True),
                     "#f4ead2", stroke="#4b2f16", stroke_width=1.5)
        body += text(cx, 88, name, 9.5, "#5a4a38", HAND, "middle")
    body += dial(55, 56.5, 40, 55, 5, 10, font=HAND, size=9, color="#3a3128", red=(50, 55))
    body += dial(151, 56.5, 40, 60, 5, 10, font=HAND, size=9, color="#3a3128")
    for x, y, r in ((20, 18, -38), (186, 18, 40), (103, 99, 3)):
        body += at(x, y, rect(-15, -5.5, 30, 11, "#e9dfb5", opacity=0.82) + path("M-15 -5.5l-2 2.7 2 2.8 -2 2.7 2 2.8M15 -5.5l2 2.7 -2 2.8 2 2.7 -2 2.8", stroke="#cfc28d", stroke_width=0.8), r=r)
    art("hud/basic-panel", w, h, body, anchor=(w, 0), place=(634, 6),
        use="HUD1 (glider 2): 0-55 mph and 0-60 ft dials. Needle angle = -130 + 260 * frame / 200 degrees, clockwise from up",
        hubs={"speed": [55, 56.5], "altitude": [151, 56.5]})
    s, d = needle(33, 9, 2.6, "#d8281c", "#6d0f08")
    art("hud/basic-needle", s, s, d + circ(s / 2, s / 2, 4, "#6b5136", stroke="#2f2114", stroke_width=1), anchor=(s / 2, s / 2),
        use="Needle for both HUD1 dials; turn about its centre")

    # Glider 3: aircraft instruments.
    w, h = 226, 118
    metal = lin((0, "#8d979f"), (0.5, "#6d7780"), (1, "#525b63"))
    body = rect(2, 2, w - 4, h - 4, metal, r=10, stroke="#20262b", stroke_width=2)
    body += rect(5, 5, w - 10, h - 10, "none", r=7.5, stroke="#b9c2c9", stroke_width=1, opacity=0.7)
    for x in (11, w - 11):
        for y in (11, h - 11):
            body += circ(x, y, 3.2, "#cdd4d9", stroke="#30383e", stroke_width=0.8) + line(x - 2, y - 1.3, x + 2, y + 1.3, "#30383e", 1)
    for cx in (60, 166):
        body += circ(cx, 59, 49, "#23292e") + circ(cx, 59, 46.5, lin((0, "#5a646c"), (1, "#c2cad0"))) + circ(cx, 59, 43.5, "#15191d")
    body += dial(60, 59, 42, 100, 5, 20, a1=130, color="#fff", size=8.5, red=(90, 104)) + text(60, 90, "MPH", 7, "#aeb8c0", anchor="middle")
    for v in range(50):
        a = math.radians(v * 7.2)
        q = 36 if v % 5 == 0 else 39
        body += line(166 + math.sin(a) * 42, 59 - math.cos(a) * 42, 166 + math.sin(a) * q, 59 - math.cos(a) * q, "#fff", 1.3 if v % 5 == 0 else 0.7, "butt")
        if v % 5 == 0:
            body += text(166 + math.sin(a) * 29, 59 - math.cos(a) * 29 + 3.2, v // 5, 9, "#fff", anchor="middle")
    body += text(166, 76, "x 10 FT", 5.4, "#aeb8c0", anchor="middle")
    art("hud/altimeter-panel", w, h, body, anchor=(w, 0), place=(634, 6),
        use="HUD2 (glider 3): 0-100 mph dial, angle = -130 + 260 * frame / 200; altimeter whose long hand turns 3 degrees "
            "per frame (once per 100 ft) and short hand 0.3", hubs={"speed": [60, 59], "altitude": [166, 59]})
    s, d = needle(36, 9, 2.3, "#ff5a36", "#5f1507")
    art("hud/altimeter-needle", s, s, d + circ(s / 2, s / 2, 4.5, "#3a4248", stroke="#0c0e10", stroke_width=1), anchor=(s / 2, s / 2),
        use="HUD2 speed needle")
    s, d = needle(37, 9, 1.9, "#ffffff", "#30383e")
    art("hud/altimeter-long-hand", s, s, d + circ(s / 2, s / 2, 4, "#3a4248", stroke="#0c0e10", stroke_width=1), anchor=(s / 2, s / 2),
        use="HUD2 altimeter, tens of feet; draw above the short hand")
    s = 50
    art("hud/altimeter-short-hand", s, s, path("M25 3L30 13L26.8 13V31H23.2V13L20 13Z", "#ffd23c", stroke="#5c4500", stroke_width=0.9, stroke_linejoin="round"),
        anchor=(25, 25), use="HUD2 altimeter, hundreds of feet")

    # Glider 4: glass cockpit.
    w, h = 316, 92
    body = rect(2, 2, w - 4, h - 4, "#0a1722", r=10, stroke="#05090d", stroke_width=2, opacity=0.9)
    body += rect(3.5, 3.5, w - 7, h - 7, "none", r=8.5, stroke="#49d3f5", stroke_width=1.2, opacity=0.8)
    body += path("M4 12Q4 4 12 4H304Q312 4 312 12V26Q160 38 4 26Z", "#8fe6ff", opacity=0.08)
    for x in (112, 212):
        body += line(x, 12, x, 53, "#49d3f5", 1, opacity=0.35)
    for x, s in ((14, "SPEED"), (122, "ALTITUDE"), (222, "DISTANCE")):
        body += text(x, 18, s, 7, "#5fbad6")
    body += text(222, 66, "DRAG", 7, "#5fbad6")
    bar = lambda n, on: "".join(rect(14 + i * 4.3, 70 - i * 0.18, 3, 9 + i * 0.18, on(i), r=0.8) for i in range(n))
    body += bar(45, lambda i: "#16394a") + line(14 + 40 * 4.3 - 0.7, 58, 14 + 40 * 4.3 - 0.7, 81, "#ff6a4d", 1.2, "butt")
    body += text(14, 65, "0", 6.5, "#5fbad6") + text(184, 65, "MAX", 6.5, "#ff8a70", anchor="end")
    art("hud/digital-panel", w, h, body, anchor=(w, 0), place=(634, 6),
        use="HUD3 (glider 4): printed figures over a speed bar; `slots` give the text positions",
        slots={"speed": slot(14, 45, 25, LCD, "#bff3ff"), "altitude": slot(122, 45, 25, LCD, "#bff3ff"),
               "distance": slot(222, 45, 25, LCD, "#bff3ff"), "resistance": slot(222, 82, 15, LCD, "#bff3ff")},
        units={"speed": "mph", "altitude": "ft", "distance": "ft"})
    tone = lambda i: "#ff5a3c" if i >= 40 else "#ffd23c" if i >= 32 else "#3fe0a0"
    art("hud/digital-speed-bar", 194, 20, at(-14, -61, bar(45, tone)), place=(332, 67),
        use="HUD3 speed bar, all lit: crop to speed frame / 225 of the width. Sits at (14, 61) in the panel")
    art("hud/wind-arrow", 18, 12, path("M17 6H5M9 1.5L2 6L9 10.5", stroke="#8fe6ff", stroke_width=2.4, stroke_linecap="round", stroke_linejoin="round"),
        anchor=(9, 6), use="`Drag Wind`: three of these drift left over 60 ticks, 20 apart, at (290, 76) in the digital panel, faded in by drag")

    def fuel(i):
        left = 1 - i / 49
        mix = lambda a, b, t: "#" + "".join(f"{round(a[k] + (b[k] - a[k]) * t):02x}" for k in range(3))
        green, yellow, red = (0, 213, 43), (255, 246, 10), (226, 32, 20)
        c = mix(yellow, green, (left - 0.5) * 2) if left > 0.5 else mix(red, yellow, left * 2)
        out = rect(1, 1, 5, 42, "#444", r=0.8)
        out += rect(1, 1 + 42 * (1 - left), 5, 42 * left, c)
        out += rect(1.2, 1.2, 2.1, 41.6, "#fff", opacity=0.36) + rect(5, 1, 1, 42, "#000", opacity=0.4)
        return out + rect(0.9, 0.9, 5.2, 42.2, "none", r=0.9, stroke="#3b3b3b", stroke_width=0.8) + line(0.9, 43, 6.1, 43, "#000", 1)

    sheet("hud/fuel-meter", 7, 44, 50, 10, fuel, 0, (3.5, 22),
          "`Fuelmeter` in all 50 steps (frame 1 is full), in the pack's style, which only covers full, half and empty")


# ---- shop -------------------------------------------------------------------

BOARD = dict(x=128, y=2, w=508, h=476)
SHOP_HINTS = [
    "Height of the ramp above sea level", "How fast you pick up speed on the ramp", "Less drag when you go too fast",
    "An old kite. Better than flapping", "A proper hang glider", "Carbon wings. Fast and light",
    "One firework, slightly used", "Twice the rocket, twice the fun", "This is probably not safe",
    "How long the rocket burns", "",
]
ROWS = {"ramp_height": 122, "ramp_acceleration": 147, "air_resistance": 172, "fuel_capacity": 375}
BAR_X, CARD_X, CARD_Y = 346, 340, {"glider": 206, "rocket": 288}


def chalk_line(x0, y0, x1, y1, w=1.8, seed=1, color=CHALK):
    rnd = random.Random(seed)
    pts = [(x0 + (x1 - x0) * i / 6 + rnd.uniform(-0.5, 0.5), y0 + (y1 - y0) * i / 6 + rnd.uniform(-0.6, 0.6)) for i in range(7)]
    return path(smooth(pts), stroke=color, stroke_width=w, stroke_linecap="round", opacity=0.93)


def shop():
    b = BOARD
    rnd = random.Random(4)
    ox, oy = b["x"], b["y"]
    X = lambda v: v - ox  # stage to board
    Y = lambda v: v - oy
    body = rect(0.5, 0.5, b["w"] - 1, b["h"] - 1, "#9d9d9d", stroke="#5a5a5a")
    edge = 17
    W, H = b["w"], b["h"]
    body += path(f"M1 1H{W - 1}L{W - edge} {edge}H{edge}Z", lin((0, "#efefef"), (0.6, "#d6d6d6"), (1, "#b4b4b4")))
    body += path(f"M1 1V{H - 1}L{edge} {H - edge}V{edge}Z", lin((0, "#ececec"), (0.6, "#d8d8d8"), (1, "#a9a9a9"), a=(0, 0), b=(1, 0)))
    body += path(f"M{W - 1} 1V{H - 1}L{W - edge} {H - edge}V{edge}Z", lin((0, "#b9b9b9"), (0.6, "#a4a4a4"), (1, "#7e7e7e"), a=(0, 0), b=(1, 0)))
    body += path(f"M1 {H - 1}H{W - 1}L{W - edge} {H - edge}H{edge}Z", lin((0, "#cfcfcf"), (0.55, "#b0b0b0"), (1, "#7f7f7f")))
    iw, ih = W - 2 * edge, H - 2 * edge
    body += rect(edge, edge, iw, ih, "#38755a", stroke="#1d3a2d", stroke_width=2)
    body += rect(edge + 1, edge + 1, iw - 2, ih - 2, rad((0, "#4b8468", 1), (1, "#356f55", 1), c=(0.55, 0.32), r=0.75))
    inner = clip(rect(edge + 1, edge + 1, iw - 2, ih - 2, "#000"))
    dust = ""
    for _ in range(24):  # wiped chalk
        x, y, w = rnd.uniform(20, W - 160), rnd.uniform(24, H - 30), rnd.uniform(80, 220)
        dust += path(f"M{x} {y}q{w / 2} {rnd.uniform(-22, 22)} {w} {rnd.uniform(-12, 12)}", stroke="#fff",
                     stroke_width=rnd.uniform(10, 26), stroke_linecap="round", opacity=0.018)
    body += g(dust, clip_path=inner)
    body += rect(edge + 1, edge + 1, iw - 2, 5, lin((0, "#000", 0.35), (1, "#000", 0)))
    body += rect(edge + 1, edge + 1, 4, ih - 2, lin((0, "#000", 0.28), (1, "#000", 0), a=(0, 0), b=(1, 0)))
    body += chalk_line(edge + 2, Y(97), W - edge - 2, Y(97), 2, 1) + chalk_line(X(466), edge + 2, X(466), Y(97), 2, 2)
    title = lambda x, y, s, size: text(X(x), Y(y), s, size, CHALK, HAND, "end")
    body += title(330, 54, "Research Funds", 20) + title(330, 84, "Cost", 20)
    for key, s in (("ramp_height", "Ramp Height"), ("ramp_acceleration", "Acceleration"), ("air_resistance", "Air Resistance")):
        body += title(BAR_X - 10, ROWS[key] + 16.5, s, 16.5) + rect(X(BAR_X), Y(ROWS[key]), 250, 21, "#fff", opacity=0.1)
    for key, s in (("glider", "Glider"), ("rocket", "Rocket")):
        body += title(BAR_X - 10, CARD_Y[key] + 45, s, 18)
        for i in range(3):
            x, y = X(CARD_X + i * 90 + 8), Y(CARD_Y[key])
            body += rect(x, y, 74, 74, "none", r=5, stroke="#e6efe9", stroke_width=1.1, opacity=0.9)
            name = f"{key}-level-{i + 2}"
            body += pack(f"shop-icons/{name}", x + 6, y + 6, 62, 62, ICON[name], opacity=0.17)
    body += text(X(566), Y(452), "Day", 14, CHALK, HAND, "end")
    art("shop/board", W, H, body, place=(ox, oy),
        use="Shop board without the pack's baked-in hint line, sharp at 2x and laid out for 25 px bars and 90 px cards. "
            "All slots are inside the board",
        slots={"funds": slot(X(342), Y(54), 20, HAND), "cost": slot(X(342), Y(84), 20, HAND),
               "hint": slot(X(382), Y(425), 15, HAND, align="center"), "day": slot(X(573), Y(452), 14, HAND)},
        bars={k: [X(BAR_X), Y(v), 250, 21] for k, v in ROWS.items()},
        cards={k: [X(CARD_X), Y(v), 270, 74] for k, v in CARD_Y.items()}, hints=SHOP_HINTS)
    art("shop/fuel-row", 470, 25, text(208, 18.5, "Fuel Capacity", 16.5, CHALK, HAND, "end") + rect(218, 2, 250, 21, "#fff", opacity=0.1),
        place=(BAR_X - 218, ROWS["fuel_capacity"] - 2), use="Fuel label and empty bar; show once a rocket is owned (`rpblock`)")

    def cells(fill, line_c, seed, scribble):
        r = random.Random(seed)
        out = ""
        for i in range(10):
            x = i * 25
            out += rect(x + 2, 2, 21, 17, fill[0], r=1.5, opacity=fill[1])
            if scribble:
                pts = []
                for k in range(8):
                    pts.append((x + 3.5 + k * 2.5, 4 + r.uniform(0, 1.6) if k % 2 else 17 - r.uniform(0, 1.6)))
                out += path(smooth(pts, tension=0.6), stroke=line_c, stroke_width=2.3, stroke_linecap="round", opacity=0.9)
            out += rect(x + 2, 2, 21, 17, "none", r=1.5, stroke=line_c, stroke_width=1.3)
        return out

    use = "Upgrade bar, all 10 cells: crop to 25 px per level. "
    art("shop/bar-owned", 250, 21, cells(("#fff", 0.35), "#ffffff", 1, True), use=use + "Levels bought (`rh3`)")
    art("shop/bar-affordable", 250, 21, cells(("#bfe9c9", 0.22), "#a9d9b8", 2, False), use=use + "Levels in reach (`rh4`), drawn first")
    art("shop/bar-hover", 250, 21, cells(("#ffe066", 0.3), "#ffe066", 3, True), use=use + "Levels up to the pointer (`rh2`)")
    art("shop/card-hover", 90, 82, rect(8, 4, 74, 74, "#ffe066", r=5, opacity=0.14) + rect(8, 4, 74, 74, "none", r=5, stroke="#ffe066", stroke_width=2.4),
        anchor=(0, 4), use="Frame over the glider or rocket under the pointer (`gl2`, `ro2`); slot n is 90 * n right of the row")
    art("shop/card-owned", 90, 82, rect(8, 4, 74, 74, "#fff", r=5, opacity=0.1) + rect(8, 4, 74, 74, "none", r=5, stroke="#fff", stroke_width=2.2),
        anchor=(0, 4), use="Frame for owned gear (`gl3`, `ro3`); draw the pack's shop icon in the middle 62 x 62 at full strength")
    for state, c, dy in (("up", "#ffffff", 0), ("over", "#ffe066", 0), ("down", "#ffc400", 1.5)):
        body = text(76, 53 + dy, "Ready?", 34, c, HAND, "middle", stroke=c, stroke_width=0.9)
        if state != "up":
            body += path(f"M18 {66 + dy}q30 -5 60 -1.5t58 -2.5", stroke=c, stroke_width=2.6, stroke_linecap="round")
        art(f"shop/ready-{state}", 152, 78, body, place=(467, 20), use=f"`flybtn` in the board's top right corner ({state} state)")


# ---- results, awards, stage select ------------------------------------------


def slab(w, h, r=10):
    """Panel cut from ice."""
    out = rect(2, 4, w - 4, h - 5, "#0b3350", r=r, opacity=0.28)
    out += rect(2, 2, w - 4, h - 6, lin((0, "#f4fcfe"), (0.5, "#dff2f7"), (1, "#bfe0ea")), r=r, stroke="#4d8fae", stroke_width=2)
    out += rect(5, 5, w - 10, h - 12, "none", r=r - 3, stroke="#fff", stroke_width=1.6, opacity=0.9)
    cp = clip(rect(6, 6, w - 12, h - 14, "#000", r=r - 3))
    glare = path(f"M{w * 0.62} 0L{w * 0.86} 0L{w * 0.5} {h}L{w * 0.26} {h}Z", "#fff", opacity=0.28)
    return out + g(glare + path(f"M{w * 0.9} 0L{w * 0.94} 0L{w * 0.58} {h}L{w * 0.54} {h}Z", "#fff", opacity=0.28), clip_path=cp)


INK, INK_SOFT = "#1d5a86", "#4c6b7d"


def results():
    w, h = 344, 304
    body = at(0, 8, slab(w, h - 8)) + cap(4, 11, w - 8, 14, 12)
    body += text(w / 2, 50, "FLIGHT REPORT", 21, INK, anchor="middle")
    slots = {}
    for i, (key, icon, s) in enumerate((("distance", "distance", "Distance"), ("altitude", "altitude", "Altitude"), ("duration", "duration", "Duration"))):
        y = 66 + i * 50
        body += rect(20, y, w - 40, 42, "#fff", r=6, opacity=0.62) + rect(20, y, w - 40, 42, "none", r=6, stroke="#8dbfd3")
        body += pack(f"achievement-icons/{icon}-earned", 27, y + 5.5, 50, 31, ICON[icon])
        body += text(90, y + 28, s, 17, "#2b3f4d")
        slots[key] = slot(w - 32, y + 29, 20, color=INK, align="right")
    body += line(20, 224, w - 20, 224, "#4d8fae", 2) + text(28, 260, "TOTAL", 24, INK)
    slots["total"] = slot(w - 32, 261, 28, color="#1f8a2c", align="right")
    body += text(w / 2, 287, "Click or press any key to continue", 10.5, INK_SOFT, anchor="middle")
    art("results/board", w, h, body, anchor=(w / 2, h / 2), place=(320, 236), slots=slots,
        use="`finishboard`: drops in once the penguin stops. Counters run in the slots")


def awards():
    for key, name in (("distance", "DISTANCE"), ("altitude", "ALTITUDE"), ("speed", "SPEED"), ("duration", "DURATION")):
        hue = {"distance": "#0a5fae", "altitude": "#3f93d6", "speed": "#1d8a22", "duration": "#7d4a96"}[key]
        w, h = 420, 172
        body = at(0, 8, slab(w, h - 8)) + cap(4, 11, w - 8, ord(key[1]), 12)
        body += rect(24, 38, 150, 96, "#fff", r=8, stroke=hue, stroke_width=2.4, opacity=0.95)
        body += text(192, 62, "ACHIEVEMENT", 13, INK_SOFT) + text(192, 90, name, 27, hue)
        body += line(192, 100, 396, 100, hue, 2, opacity=0.5)
        body += text(192, 132, "Reward", 15, INK_SOFT)
        body += text(w / 2, 154, "Click to collect", 10.5, INK_SOFT, anchor="middle")
        art(f"awards/plaque-{key}", w, h, body, anchor=(w / 2, h / 2), place=(320, 250),
            slots={"reward": slot(396, 134, 24, color="#1f8a2c", align="right")}, icon=[33, 47, 132, 80.75],
            use=f"`!ach{key[:3]}a` award plaque. Draw the pack's {key} icon in `icon`: pending, then earned after 9 ticks")
    w, h = 232, 44
    body = rect(2, 3.5, w - 4, h - 5, "#0b2438", r=9, opacity=0.35)
    body += rect(2, 2, w - 4, h - 6, "#1f7fc4", r=8, stroke="#0f4f86", stroke_width=2)
    body += rect(3.5, 3.5, w - 7, 17, lin((0, "#fff", 0.5), (1, "#6cc7f2", 0.7)), r=6) + rect(4.5, 4.5, w - 9, h - 11, "none", r=5.5, stroke="#d9f1ff", opacity=0.7)
    body += label(14, 26.5, "FUNDS", 14, edge="#0f4f86", ew=2.4)
    art("awards/cash-panel", w, h, body, anchor=(w / 2, 0), place=(320, 6), slots={"cash": slot(w - 14, 28, 19, align="right")},
        use="`achcash`: slides in from y = -50 to 6 while the reward is added")


STAGES = ["5", "10", "20", "35", "50"]


def ramp_icon(x, y, w, h, frac):
    """Tiny side view of a ramp; `frac` is its height against the tallest."""
    top = y + h - 7 - (h - 14) * frac
    run = (h - 14) * frac + 4
    x0 = x + (w - run - 26) / 2
    pts = f"M{x0} {y + h}V{top}H{x0 + 9}Q{x0 + 12} {top} {x0 + 14} {top + 2}L{x0 + 9 + run} {y + h - 8}Q{x0 + 14 + run} {y + h - 4.5} {x0 + 26 + run} {y + h - 7}V{y + h}Z"
    return (path(pts, ICE, stroke="#2f6d92", stroke_width=1.1, stroke_linejoin="round")
            + path(f"M{x0} {top}H{x0 + 9}Q{x0 + 12} {top} {x0 + 14} {top + 2}L{x0 + 9 + run} {y + h - 8}Q{x0 + 14 + run} {y + h - 4.5} {x0 + 26 + run} {y + h - 7}",
                   stroke="#fff", stroke_width=3.4, stroke_linecap="round", stroke_linejoin="round"))


def padlock(s=1.0):
    """Centred on (0, 0), 40 by 52 at scale 1."""
    out = path("M-12 -4V-13A12 12 0 0 1 12 -13V-4", stroke="#222b31", stroke_width=9)
    out += path("M-12 -4V-13A12 12 0 0 1 12 -13V-4", stroke="#c9d2d8", stroke_width=5.5)
    out += rect(-19, -5, 38, 30, lin((0, "#ffd86b"), (0.5, "#f5b52a"), (0.51, "#d8930f"), (1, "#e6a51f")), r=5, stroke="#222b31", stroke_width=2)
    out += circ(0, 7, 4.2, "#3a2a06") + path("M-2 8H2L3.2 18H-3.2Z", "#3a2a06")
    return g(out, transform=f"scale({s})")


def stage_select():
    body = rect(0, 0, 640, 99, lin((0, "#7fc4ea"), (0.8, "#cfeefa"), (1, "#e4fdff")))
    body += rect(0, 93, 640, 6, "#0f4f86") + rect(0, 93, 640, 1.6, "#6cc7f2")
    art("stage/top-bar", 640, 99, body, place=(0, 0), use="Strip behind the five stage buttons; the pack's ramp preview fills (0, 98.5) to (640, 480)")
    w, h = 116, 78
    for i, ft in enumerate(STAGES):
        for state in ("up", "over", "down"):
            dy = 2 if state == "down" else 0
            body = rect(3, 5, w - 6, h - 7, "#0b3350", r=9, opacity=0.35)
            body += rect(3, 3 + dy, w - 6, h - 9, "#3a93d2", r=8, stroke="#0f4f86", stroke_width=2)
            cp = clip(rect(4, 4 + dy, w - 8, h - 11, "#000", r=7))
            inner = rect(4, 4 + dy, w - 8, h - 11, lin((0, "#a8dcf6"), (0.62, "#5fb2e4"), (1, "#3a93d2")))
            inner += rect(4, 56 + dy, w - 8, 20, "#12558d") + ramp_icon(4, 6 + dy, w - 8, 50, [0.16, 0.32, 0.52, 0.74, 1][i])
            body += g(inner, clip_path=cp)
            body += label(w / 2, 68.5 + dy, f"{ft} ft", 12.5, edge="#0a3f6b", ew=2, anchor="middle")
            if state == "over":
                body += rect(4, 4, w - 8, h - 11, "#fff", r=7, opacity=0.2)
            body += rect(5.2, 5.2 + dy, w - 10.4, h - 13.4, "none", r=6, stroke="#fff", stroke_width=1.6 if state == "over" else 1, opacity=0.95 if state == "over" else 0.6)
            art(f"stage/button-{ft}-{state}", w, h, body, anchor=(w / 2, h / 2), place=(64 + 128 * i, 47), use=f"Stage button {i + 1} ({state} state)")
    glow = rect(8, 8, w, h - 4, "#fff", r=12, filter=blur(4)) + rect(9, 9, w - 2, h - 6, "#ffe066", r=11, filter=blur(2.5), opacity=0.9)
    art("stage/button-glow", w + 16, h + 12, glow, anchor=((w + 16) / 2, (h + 12) / 2 + 1),
        use="Behind a stage button; opacity = 120 - pointer distance, as `sbtnNb`, and full on the chosen stage")
    lock = rect(3, 3, w - 6, h - 9, "#0b1c28", r=8, opacity=0.62) + at(w / 2, 34, padlock(0.82))
    art("stage/button-locked", w, h, lock, anchor=(w / 2, h / 2), use="Cover for a locked stage button (`sbtnNd`)")
    art("stage/padlock", 96, 118, at(48, 57, padlock(2)), anchor=(48, 59), place=(320, 250),
        use="On the 70% dark cover (`stagehide`) of a locked stage; the unlock text goes below it")
    body = path("M4 10L9 15.5L18.5 4", stroke="#1f8a2c", stroke_width=3.6, stroke_linecap="round", stroke_linejoin="round") + text(25, 14.8, "Completed", 12, "#1f8a2c")
    art("stage/completed", 104, 20, body, use="Replaces the reward line once an achievement is earned (`acdisre` frame 5)")
    # Same frame as the pack's achievement icons, in gold, with the ending's iceberg.
    body = rect(0, 0, 50, 30.6, "#ffe9a3", r=0.8) + rect(1.3, 1.3, 47.4, 14.7, "#f2b932") + rect(1.3, 16, 47.4, 13.3, "#c97f08")
    for dx, dy, c in ((0.8, 0.8, "#ffe9a3"), (0, 0, "#2b1c00")):
        body += path(f"M{12 + dx} {23.5 + dy}L{17 + dx} {13 + dy}L{21.5 + dx} {15.5 + dy}L{26 + dx} {6.5 + dy}L{31 + dx} {12.5 + dy}L{34 + dx} {11.5 + dy}L{38.5 + dx} {23.5 + dy}Z"
                     f"M{26 + dx} {6.5 + dy}L{24 + dx} {13 + dy}L{27.5 + dx} {17 + dy}L{25 + dx} {23.5 + dy}", stroke=c, stroke_width=1.3, stroke_linejoin="round", stroke_linecap="round")
    art("stage/ending-earned", 50, 31, body, place=(13, 379), use="Covers the grey '?' icon baked into the pack's 50 ft preview once the game is finished (`acend` frame 2)")


# ---- hints, options, erase --------------------------------------------------


def tilt_icon(x, y, r, mood=None):
    return at(x, y, penguin(0, 15, 30, mood=mood), r=r)


def hints():
    def panel(w, h):
        return rect(2, 2, w - 4, h - 4, "#0b2438", r=10, opacity=0.78) + rect(4, 4, w - 8, h - 8, "none", r=8, stroke="#d9f1ff", stroke_width=1.2, opacity=0.6)

    use = "Hint after the jump, faded in and out. "
    w, h = 336, 70
    body = panel(w, h) + keycap(16, 14, "left") + keycap(46, 14, "right") + text(44, 57, "or A and D", 9, "#bfe3f5", anchor="middle")
    body += at(108, 36, path("M-12 13A18 18 0 0 1 -12 -13M-12 -13l-6.5 1.5M-12 -13l1 6.5M12 -13A18 18 0 0 1 12 13M12 13l6.5 -1.5M12 13l-1 -6.5", stroke="#ffe066", stroke_width=2.2, stroke_linecap="round", stroke_linejoin="round")
                 + g(penguin(0, 11, 22), transform="rotate(78)"))
    body += text(142, 32, "Tilt in the air", 15) + text(142, 50, "Hit the water flat and fast to bounce", 9.4, "#bfe3f5")
    art("hints/tilt", w, h, body, anchor=(w / 2, h / 2), place=(320, 416), use=use + "`hint1`, without a glider")
    body = panel(w, h) + keycap(16, 14, "left") + keycap(46, 14, "right") + text(44, 57, "or A and D", 9, "#bfe3f5", anchor="middle")
    body += path("M88 24C104 56 118 50 128 26", stroke="#ffe066", stroke_width=2.4, stroke_linecap="round", stroke_dasharray="4 4.4") + path("M123.5 29.5L128.8 23.5L131 31.2", stroke="#ffe066", stroke_width=2.4, stroke_linecap="round", stroke_linejoin="round")
    body += text(142, 32, "Steer the glider", 15) + text(142, 50, "Dive for speed, then pull up to climb", 9.4, "#bfe3f5")
    art("hints/glide", w, h, body, anchor=(w / 2, h / 2), place=(320, 416), use=use + "`hint2`, with a glider")
    body = panel(w, h) + keycap(16, 20, "SPACE", 92, True)
    body += at(124, 35, pack("rockets/rocket-level-2", -9, -28, 18, 56, (396, 96, 232, 832)), r=0)
    body += text(142, 32, "Fire the rocket", 15) + text(142, 50, "Hold it down. Fuel runs out quickly!", 9.4, "#bfe3f5")
    art("hints/rocket", w, h, body, anchor=(w / 2, h / 2), place=(320, 416), use=use + "`hint3`, with a rocket")


def options():
    w, h = 214, 214
    body = path(f"M12 2H76Q84 2 84 10V26H{w - 10}Q{w - 2} 26 {w - 2} 34V{h}H2V12Q2 2 12 2Z", "#0b2438", stroke="#6cc7f2", stroke_width=1.6, opacity=0.95)
    body += text(43, 19, "OPTIONS", 11.5, "#d9f1ff", anchor="middle")
    rows = {"quality": 38, "skip_cutscenes": 68, "show_controls": 98, "mute": 128}
    for key, s in (("quality", "Quality"), ("skip_cutscenes", "Skip cutscenes"), ("show_controls", "Show hints"), ("mute", "Mute sound")):
        body += text(16, rows[key] + 17.5, s, 13, "#fff") + line(12, rows[key] + 28, w - 12, rows[key] + 28, "#2b5876", 1)
    art("options/panel", w, h, body, anchor=(0, h), place=(8, 480), tab=[0, 0, 86, 28],
        use="Options drawer. At rest only the 26 px tab shows (anchor at y = 666); it slides up over 14 ticks while pointed at. "
            "Rows are 28 px high at `rows`; controls sit against x = 200",
        rows={k: [8, v, w - 16, 28] for k, v in rows.items()}, back=[w / 2, 184])
    art("options/row-highlight", w - 16, 28, rect(0, 0, w - 16, 28, "#6cc7f2", r=5, opacity=0.22), use="Behind the row under the pointer")
    box = lambda on: (rect(1.5, 1.5, 19, 19, "#fff" if on else "#17415f", r=4, stroke="#6cc7f2", stroke_width=1.6)
                      + (path("M6 11.5L10 15.5L17 6.5", stroke="#1f8a2c", stroke_width=3.4, stroke_linecap="round", stroke_linejoin="round") if on else ""))
    for name, on in (("on", True), ("off", False)):
        art(f"options/check-{name}", 22, 22, box(on), anchor=(22, 11), use=f"Checkbox, {name}; anchor at (200, row + 14)")
    for i, q in enumerate(("low", "medium", "high")):
        body = "".join(rect(2 + k * 9, 12 - k * 4, 7, 6 + k * 4, "#6cc7f2" if k <= i else "#17415f", r=1.5, stroke="#6cc7f2", stroke_width=0.9) for k in range(3))
        art(f"options/quality-{q}", 90, 22, text(58, 14.8, q.title(), 12, "#d9f1ff", anchor="end") + at(61, 0, body), anchor=(90, 11),
            use=f"`qualitymc` frame {i + 1}; anchor at (200, row + 14)")
    button("options/button-back", 170, 34, "MAIN MENU", 14, "Options: leave to the main menu", BLUE)
    w, h = 214, 112
    body = rect(2, 2, w - 4, h - 4, "#0b2438", r=8, stroke="#6cc7f2", stroke_width=1.6)
    body += text(w / 2, 30, "Back to the main menu?", 13, anchor="middle") + text(w / 2, 48, "This flight will not count.", 10, "#bfe3f5", anchor="middle")
    art("options/confirm", w, h, body, anchor=(w / 2, h), buttons={"yes": [58, 80], "no": [156, 80]},
        use="`btnconfirm`, drawn over the lower part of the drawer; centre the common yes and no buttons on `buttons`")


def erase():
    w, h = 380, 214
    body = at(0, 8, slab(w, h - 8)) + cap(4, 11, w - 8, 77, 12)
    body += at(62, 128, penguin(0, 38, 78, mood="sad", feet=[250, 360], flipper=8))
    body += text(116, 62, "Erase everything?", 21, "#a3170d") + text(116, 90, "Your upgrades, money and", 12.5, "#2b3f4d")
    body += text(116, 108, "achievements will be gone for good.", 12.5, "#2b3f4d")
    art("erase/panel", w, h, body, anchor=(w / 2, h / 2), place=(320, 236), buttons={"yes": [170, 160], "no": [286, 160]},
        use="Clear data screen, over the title backdrop; centre the common yes and no buttons on `buttons`")


def common():
    button("common/button-yes", 84, 38, "YES", 16, "Confirm", RED)
    button("common/button-no", 84, 38, "NO", 16, "Cancel", BLUE)
    button("common/button-skip", 84, 30, "SKIP", 13, "Skip the opening; bottom right", GREY)
    rnd = random.Random(2)
    pts = [(12 + 9.6 * math.cos(i * math.tau / 9) * rnd.uniform(0.85, 1.08), 12 + 9.6 * math.sin(i * math.tau / 9) * rnd.uniform(0.85, 1.08)) for i in range(9)]
    art("common/snowflake", 24, 24, path(smooth(pts, True), "#fff"), anchor=(12, 12),
        use="Snow of the fade in and out: enters at x = 640-740, moving left 40-60 px per tick; scale 30-120%")


def build():
    hud()
    shop()
    results()
    awards()
    stage_select()
    hints()
    options()
    erase()
    common()
