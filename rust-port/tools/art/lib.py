"""Drawing helpers shared by the art modules. All units are Flash stage pixels."""
import math
import random
from html import escape

# Colours sampled from the author's pack, so new art sits beside it.
ICE = "#d8f0f2"
ICE_EDGE = "#c4d3d5"
SNOW_LINE = "#c3c8ca"
BODY = "#444444"
BODY_LIGHT = "#666666"
BEAK = "#ffaa00"
LOGO_RED, LOGO_RED_DARK = "#e60000", "#9e0000"
LOGO_CYAN, LOGO_CYAN_DARK = "#00cfe8", "#00a9bf"
SEA_TOP, SEA_MID, SEA_DEEP = "#3a8ac1", "#1b5487", "#103c67"
CHALK = "#ffffff"
UI, HAND, LCD, SERIF = "Archivo Black", "Gloria Hallelujah", "Share Tech Mono", "Old Standard TT"

ART = []  # one dict per image, in the order drawn
_defs = []


def n(v):
    return f"{v:.2f}".rstrip("0").rstrip(".") if isinstance(v, float) else str(v)


def attrs(kw):
    return "".join(
        f' {k.rstrip("_").replace("_", "-")}="{n(v)}"' for k, v in kw.items() if v is not None
    )


def el(tag, body=None, **kw):
    return f"<{tag}{attrs(kw)}/>" if body is None else f"<{tag}{attrs(kw)}>{body}</{tag}>"


def _define(tag, body, **kw):
    ref = f"d{len(_defs)}"
    _defs.append(el(tag, body, id=ref, **kw))
    return f"url(#{ref})"


def _stops(stops):
    out = ""
    for s in stops:
        out += el("stop", offset=s[0], stop_color=s[1], stop_opacity=s[2] if len(s) > 2 else None)
    return out


def lin(*stops, a=(0, 0), b=(0, 1), user=False):
    """Linear gradient; stops are (offset, colour[, opacity]). Vertical unless a/b say otherwise."""
    return _define(
        "linearGradient", _stops(stops), x1=a[0], y1=a[1], x2=b[0], y2=b[1],
        gradientUnits="userSpaceOnUse" if user else None,
    )


def rad(*stops, c=(0.5, 0.5), r=0.5, user=False):
    return _define(
        "radialGradient", _stops(stops), cx=c[0], cy=c[1], r=r,
        gradientUnits="userSpaceOnUse" if user else None,
    )


def blur(sd):
    body = el("feGaussianBlur", stdDeviation=sd)
    return _define("filter", body, x="-50%", y="-50%", width="200%", height="200%")


def clip(shape):
    return _define("clipPath", shape)


def g(*body, **kw):
    return el("g", "".join(body), **kw)


def at(x, y, *body, r=0, s=1, sy=None, **kw):
    """Group moved to (x, y), then rotated, then scaled."""
    t = f"translate({n(float(x))} {n(float(y))})"
    if r:
        t += f" rotate({n(float(r))})"
    if s != 1 or sy is not None:
        t += f" scale({n(float(s)) if abs(s) > 0.1 else s:}{'' if sy is None else f' {sy}'})"
    return g(*body, transform=t, **kw)


def path(d, fill="none", **kw):
    return el("path", d=d, fill=fill, **kw)


def rect(x, y, w, h, fill, r=None, **kw):
    return el("rect", x=x, y=y, width=w, height=h, rx=r, fill=fill, **kw)


def circ(x, y, r, fill, **kw):
    return el("circle", cx=x, cy=y, r=r, fill=fill, **kw)


def ell(x, y, rx, ry, fill, **kw):
    return el("ellipse", cx=x, cy=y, rx=rx, ry=ry, fill=fill, **kw)


def line(x1, y1, x2, y2, stroke, w=1, cap="round", **kw):
    return el("line", x1=x1, y1=y1, x2=x2, y2=y2, stroke=stroke, stroke_width=w,
              stroke_linecap=cap, **kw)


def text(x, y, s, size, fill="#fff", font=UI, anchor="start", **kw):
    return el("text", escape(str(s)), x=x, y=y, font_size=size, fill=fill, font_family=font,
              text_anchor=anchor, **kw)


def label(x, y, s, size, fill="#fff", edge="#222", ew=3, **kw):
    """Text with an outline behind it."""
    return (
        text(x, y, s, size, edge, stroke=edge, stroke_width=ew, stroke_linejoin="round", **kw)
        + text(x, y, s, size, fill, **kw)
    )


def poly(pts, close=True):
    return "M" + "L".join(f"{x:.2f} {y:.2f}" for x, y in pts) + ("Z" if close else "")


def smooth(pts, close=False, tension=1.0, move=True):
    """Catmull-Rom curve through the points, as cubic beziers."""
    m = len(pts)
    d = f"M{pts[0][0]:.2f} {pts[0][1]:.2f}" if move else ""
    for i in range(m if close else m - 1):
        p = [pts[(i + k) % m] if close else pts[min(max(i + k, 0), m - 1)] for k in (-1, 0, 1, 2)]
        c1 = [p[1][a] + (p[2][a] - p[0][a]) / 6 * tension for a in (0, 1)]
        c2 = [p[2][a] - (p[3][a] - p[1][a]) / 6 * tension for a in (0, 1)]
        d += f"C{c1[0]:.2f} {c1[1]:.2f} {c2[0]:.2f} {c2[1]:.2f} {p[2][0]:.2f} {p[2][1]:.2f}"
    return d + ("Z" if close else "")


def art(name, w, h, *body, anchor=(0, 0), use="", **extra):
    """Registers one PNG. `anchor` is the registration point, from the image's top left."""
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
        f'width="{w}" height="{h}" viewBox="0 0 {w} {h}">'
        + (f"<defs>{''.join(_defs)}</defs>" if _defs else "")
        + "".join(body)
        + "</svg>\n"
    )
    _defs.clear()
    ART.append({"name": name, "w": w, "h": h, "svg": svg, "anchor": anchor, "use": use, **extra})


def sheet(name, cw, ch, count, cols, draw, fps, anchor, use, loop=False, **extra):
    """Registers an animation laid out in a grid, left to right, then down."""
    rows = math.ceil(count / cols)
    cell = clip(rect(0, 0, cw, ch, "#000"))
    body = "".join(
        at(i % cols * cw, i // cols * ch, g(draw(i), clip_path=cell)) for i in range(count)
    )
    art(name, cw * cols, ch * rows, body, anchor=anchor, use=use,
        frames={"count": count, "cols": cols, "rows": rows, "size": [cw, ch], "fps": fps,
                "loop": loop}, **extra)


# ---- snow -------------------------------------------------------------------


def snow_edges(length, seed, thick, grain, icicles, bump, long, pins=()):
    """Offsets along a surface: [(s, up)], [(s, down)]. All pieces start and end alike, so any
    two fit together. `pins` are further places where a piece may be cut."""
    rnd = random.Random(seed)
    k = max(3, round(length / grain))
    up = [(i * length / k + (rnd.uniform(-0.2, 0.2) * grain if 0 < i < k else 0),
           rnd.uniform(0, bump) if 0 < i < k else bump / 2) for i in range(k + 1)]
    down, s, w = [(0.0, thick)], grain * 0.9, grain / 11
    while s < length - grain * 0.7:
        t = thick * rnd.uniform(0.72, 1.25)
        if rnd.random() < icicles and s < length - 3 * grain:
            tip = t + rnd.uniform(0.45, 1) * long
            down += [(s, t), (s + 3.4 * w, t + (tip - t) * 0.5), (s + 5 * w, tip), (s + 6.4 * w, tip - w),
                     (s + 7.6 * w, t + (tip - t) * 0.35), (s + 11 * w, t * 0.95)]
            s += grain * 1.9
        else:
            down.append((s, t))
            s += grain * rnd.uniform(0.8, 1.4)
    for pin in pins:
        up = sorted([p for p in up if abs(p[0] - pin) > grain * 0.5] + [(pin, bump / 2)])
        down = sorted([p for p in down if abs(p[0] - pin) > grain * 0.7] + [(pin, thick)])
    return up, down + [(length, thick)]


def snow(surface, length, seed, tile=False, thick=16, grain=11, icicles=0.16, bump=2.4, long=34, edge=1.2,
         over=0, pins=()):
    """Snow lying on `surface(s) -> (x, y)` and hanging straight down below it: white on top and
    grey towards the lower edge, like the pack's ramps. `over` rounds the far end off past it."""
    up, down = snow_edges(length, seed, thick, grain, icicles, bump, long, pins)
    if tile:
        up = [(s + p * length, o) for p in (-1, 0, 1) for s, o in up[:-1]]
        down = [(s + p * length, o) for p in (-1, 0, 1) for s, o in down[:-1]]
    else:
        up, down = [(-2 * grain, up[0][1])] + up, [(-2 * grain, thick)] + down
        if not over:
            up, down = up + [(length + 2 * grain, up[-1][1])], down + [(length + 2 * grain, thick)]
    top = [(surface(s)[0], surface(s)[1] - o) for s, o in up]
    low = [(surface(s)[0], surface(s)[1] + o) for s, o in down]
    if over:
        x, y = surface(length)
        top[-1] = (x + over * 0.3, y - bump * 0.3)
        low = low[:-1] + [(x + over * 0.4, y + thick * 0.95), (x + over, y + thick * 0.45)]
    joint = f"L{low[-1][0]:.2f} {low[-1][1]:.2f}"
    d = smooth(top) + joint + smooth(low[::-1], move=False) + "Z"
    lit = smooth([(x, y - 3) for x, y in top], move=True) + "".join(
        f"L{surface(s)[0]:.2f} {surface(s)[1] + thick * 0.36:.2f}" for s, _ in up[::-1]) + "Z"
    return (g(path(d, "#dfe3e4") + path(lit, "#fff", filter=blur(thick * 0.2), stroke="#fff",
                                        stroke_width=thick * 0.2), clip_path=clip(path(d, "#000")))
            + path(smooth(low), stroke=SNOW_LINE, stroke_width=edge))


def blob(x, y, w, h, seed, k=11, wob=0.13, **kw):
    """A lumpy heap, for snow and dust."""
    rnd = random.Random(seed)
    pts = []
    for i in range(k):
        a = math.tau * i / k
        q = 1 + rnd.uniform(-wob, wob)
        pts.append((x + math.cos(a) * w / 2 * q, y + math.sin(a) * h / 2 * q))
    return path(smooth(pts, True), **kw)


# ---- penguin ----------------------------------------------------------------

PENGUIN_W, PENGUIN_H = 668.0, 832.0  # units of the outlines below
_BODY = ("M583 221C520 90 430 0 329 0C130 0 0 250 0 540C0 590 3 640 7 684C50 780 160 832 300 832"
         "C420 832 530 800 600 747C630 725 646 700 646 674C650 640 653 590 653 540"
         "C653 440 645 350 625 265Z")
_BELLY = ("M620 262C460 275 383 390 383 540C383 630 385 700 395 779C470 790 540 775 600 747"
          "C630 725 646 700 646 674C650 640 653 590 653 540C653 440 645 350 625 265Z")
_SHINE = "M36 387C90 170 210 17 340 17C390 17 430 40 466 72C260 40 110 190 36 387Z"
_BEAK = "M583 221C612 225 648 243 666 267C650 280 620 286 593 285C593 260 590 240 583 221Z"


def _eye(x, y, r, look=(0, 0), mood=None, flip=1):
    out = ""
    if mood == "shut":
        return path(f"M{x - r} {y}Q{x} {y + r} {x + r} {y}", stroke="#000", stroke_width=12,
                    stroke_linecap="round")
    if mood in ("wide", "shock"):
        out += circ(x, y, r * 1.75, "#fff")
    out += circ(x + look[0], y + look[1], r * (0.7 if mood == "shock" else 1), "#000")
    hx, hy, hr = x + look[0] - r * 0.3, y + look[1] - r * 0.36, r * 0.42
    out += circ(hx, hy, hr, "#fff", opacity=0.92)
    if mood == "angry":
        out += path(f"M{x - 48 * flip} {y - 62}L{x + 46 * flip} {y - 26}", stroke="#111",
                    stroke_width=17, stroke_linecap="round")
    if mood == "sad":
        out += path(f"M{x - 46 * flip} {y - 40}Q{x - 6 * flip} {y - 78} {x + 34 * flip} {y - 86}", stroke="#111",
                    stroke_width=13, stroke_linecap="round")
    return out


def _flipper(angle, light=False):
    """Hangs from the shoulder; positive angles swing it forward and up."""
    fill = "#565656" if not light else "#606060"
    return at(338, 420, path(
        "M-46 -18C-20 -40 40 -34 62 -4C70 60 40 180 -2 262C-14 274 -26 268 -30 252"
        "C-52 160 -62 60 -46 -18Z", fill) + path(
        "M62 -4C70 60 40 180 -2 262C-14 274 -26 268 -30 252C4 190 34 80 30 -30C44 -24 54 -16 62 -4Z",
        "#3a3a3a"), r=-angle)


def _foot(x, y=812, r=0):
    return at(x, y, path("M-60 -34C-20 -52 34 -40 74 -8C86 6 80 22 62 24L-50 24C-68 18 -72 -20 -60 -34Z",
                         BEAK), r=r)


def penguin(x, y, h, r=0, mood=None, look=(0, 0), flipper=None, feet=None, flip=False, beak=0,
            extra=""):
    """Side view. (x, y) is the point between the feet; `h` the body height without feet."""
    s = h / PENGUIN_H
    out = ""
    for f in feet or []:
        out += _foot(*f) if isinstance(f, tuple) else _foot(f)
    out += path(_BODY, BODY) + path(_BELLY, "#fff") + path(_SHINE, BODY_LIGHT)
    if beak:
        out += path("M592 262C606 268 630 280 640 300C626 318 606 312 594 300Z", "#d98700",
                    transform=f"rotate({beak} 592 262)")
    out += path(_BEAK, BEAK) + _eye(522, 211, 27, look, mood)
    if flipper is not None:
        out += _flipper(flipper)
    out += extra
    return at(x, y, g(out, transform=f"translate({-PENGUIN_W / 2} {-PENGUIN_H})"), r=r,
              s=-s if flip else s, sy=s)


def penguin_front(x, y, h, r=0, mood=None, look=(0, 0), arms=None, feet=True, extra=""):
    """Front view, after the penguin in the logo."""
    s = h / PENGUIN_H
    out = ""
    if feet:
        out += _foot(200) + g(_foot(-468), transform="scale(-1 1)")
    for side in (1, -1):
        if arms is not None:
            t = "" if side == 1 else "translate(668 0) scale(-1 1)"
            out += g(at(70, 390, path("M20 -30C-30 -10 -60 60 -70 150C-78 210 -70 262 -56 266"
                                      "C-20 230 30 130 50 40Z", "#3a3a3a"), r=arms), transform=t or None)
    out += path("M334 0C140 0 20 250 20 540C20 600 24 640 30 684C80 780 200 832 334 832"
                "C468 832 588 780 638 684C644 640 648 600 648 540C648 250 528 0 334 0Z", BODY)
    out += path("M334 300C200 250 116 390 116 545C116 690 200 800 334 800C468 800 552 690 552 545"
                "C552 390 468 250 334 300Z", "#fff")
    out += path("M66 380C110 190 210 30 330 22C400 20 440 44 474 76C290 56 140 190 66 380Z", BODY_LIGHT)
    out += _eye(236, 222, 27, look, mood) + _eye(432, 222, 27, look, mood, flip=-1)
    if mood == "shock":
        out += ell(334, 320, 30, 24, "#7a3d00")
    out += path("M278 262C300 236 368 236 390 262C380 296 356 326 334 330C312 326 288 296 278 262Z", BEAK)
    out += extra
    return at(x, y, g(out, transform=f"translate({-PENGUIN_W / 2} {-PENGUIN_H})"), r=r, s=s)


# ---- clouds -----------------------------------------------------------------

CLOUDS = [  # circles as (x, y, r) on a base line of y = 0
    [(-96, -20, 20), (-66, -34, 32), (-22, -56, 46), (28, -42, 40), (66, -28, 28), (96, -17, 17)],
    [(-70, -18, 18), (-40, -32, 30), (2, -40, 38), (42, -26, 26), (68, -13, 13)],
    [(-136, -16, 16), (-104, -30, 28), (-62, -44, 38), (-12, -62, 50), (44, -44, 40), (88, -34, 32),
     (124, -18, 18)],
]


def cloud(kind, x, y, s=1.0, shade="#d3e7f3", **kw):
    """A flat-bottomed cloud whose base is centred on (x, y)."""
    c = CLOUDS[kind]
    lo, hi = c[0][0], c[-1][0]
    outline = "".join(circ(cx, cy, r, "#000") for cx, cy, r in c)
    outline += rect(lo, -c[0][2] - 2, hi - lo, c[0][2] + 2, "#000", r=2)
    cp = clip(outline)
    lit = "".join(circ(cx, cy - r * 0.2, r, "#fff") for cx, cy, r in c)
    return at(x, y, g(rect(-190, -130, 380, 140, shade) + lit, clip_path=cp), s=s, **kw)


# ---- buttons ----------------------------------------------------------------


def button(name, w, h, caption, size, use, hue=("#5bb8ec", "#1f7fc4", "#0f4f86"), glyph=None):
    """Glossy button in the split-tone style of the achievement icons: up, over and down."""
    top, base, edge = hue
    for state in ("up", "over", "down"):
        press = 1.5 if state == "down" else 0
        lift = {"up": 0, "over": 0.22, "down": -0.18}[state]
        tone = "#fff" if lift > 0 else "#000"
        body = rect(2, 3.5, w - 4, h - 5, "#0b2438", r=8, opacity=0.35)
        body += rect(2.5, 2 + press, w - 5, h - 6, base, r=7, stroke=edge, stroke_width=2)
        cp = clip(rect(3.5, 3 + press, w - 7, h - 8, "#000", r=6))
        shine = rect(3, 3 + press, w - 6, (h - 7) * 0.48, lin((0, "#fff", 0.55), (1, top, 0.75)))
        body += g(shine, clip_path=cp)
        if lift:
            body += rect(3.5, 3 + press, w - 7, h - 8, tone, r=6, opacity=abs(lift))
        ring = "#fff" if state == "over" else "#d9f1ff"
        body += rect(4.5, 4 + press, w - 9, h - 10, "none", r=5, stroke=ring,
                     stroke_width=1.4, opacity=0.9 if state == "over" else 0.55)
        if caption:
            body += label(w / 2, h / 2 + size * 0.35 - 0.6 + press, caption, size, edge=edge,
                          ew=size * 0.16, anchor="middle")
        if glyph:
            body += at(w / 2, h / 2 - 1 + press, glyph)
        art(f"{name}-{state}", w, h, body, anchor=(w / 2, h / 2), use=f"{use} ({state} state)")
