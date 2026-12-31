"""Flight scene: sky, clouds, sea, ramps and effects."""
import math
import random

from lib import *

# ---- sky --------------------------------------------------------------------

# The original stepped `sky` to frame round(height * 0.75) - 50. These are the frames at which each
# picture is fully shown; the game fades between neighbours.
SKY = [
    (1, "ground", ("#8fd0f0", "#bfe8f8", "#e4fdff")),
    (60, "low", ("#4fa9e2", "#8ccdf0", "#cdf0fc")),
    (150, "high", ("#1f6fbd", "#4b9fdc", "#9ad4f2")),
    (260, "thin-air", ("#0b3576", "#1f62ab", "#5da6dc")),
    (400, "edge", ("#040f2e", "#0d2c66", "#2b6cb0")),
    (560, "space", ("#01030c", "#050d26", "#0f2a5c")),
]


def sky(c):
    return rect(0, 0, 640, 480, lin((0, c[0]), (0.55, c[1]), (1, c[2])))


def star(x, y, r, o):
    d = f"M0 {-r}Q0 0 {r} 0Q0 0 0 {r}Q0 0 {-r} 0Q0 0 0 {-r}Z"
    return at(x, y, path(d, "#fff", opacity=o))


def skies():
    for i, (frame, name, c) in enumerate(SKY):
        art(f"sky/sky-{i}-{name}", 640, 480, sky(c), use=f"Sky, fully shown at sky frame {frame}",
            sky_frame=frame)
    rnd = random.Random(7)
    body = ""
    for _ in range(150):
        x, y = rnd.uniform(4, 636), rnd.uniform(4, 476)
        body += circ(x, y, rnd.choice([0.45, 0.6, 0.6, 0.9]), "#fff", opacity=rnd.uniform(0.35, 0.95))
    for _ in range(14):
        body += star(rnd.uniform(12, 628), rnd.uniform(12, 468), rnd.uniform(2.6, 4.6), rnd.uniform(0.6, 1))
    art("sky/stars", 640, 480, body, tile="xy",
        use="Stars; fade in from sky frame 260 to 400. Tiles both ways, so it may drift")

    rnd = random.Random(21)
    body = ""
    for _ in range(46):
        w, x, y = rnd.uniform(90, 330), rnd.uniform(0, 1000), rnd.uniform(12, 888)
        t, o = rnd.uniform(0.7, 2.0), rnd.uniform(0.25, 0.7)
        for ox in (0, -1000):
            body += path(f"M{x + ox} {y}Q{x + ox + w * 0.8} {y - t} {x + ox + w} {y}Q{x + ox + w * 0.8} "
                         f"{y + t} {x + ox} {y}Z", "#fff", opacity=o)
    art("sky/wind-streaks", 1000, 900, body, anchor=(0, 450), tile="x",
        use="`skybg`: repeat across, centre on the player's y, alpha = speed / 200")


def clouds():
    sizes = [(264, 118), (194, 88), (326, 128)]
    for i, (w, h) in enumerate(sizes):
        art(f"clouds/cloud-{i + 1}", w, h, cloud(i, w / 2 + [0, -2, 6][i], h - 5), anchor=(w / 2, h / 2),
            use=f"Cloud{i + 1}; the original shows six, in random sizes and opacity")


# ---- sea --------------------------------------------------------------------


def wave(period, width, amp, phase, base):
    """Scalloped top edge: round troughs meeting in soft crests, as in the stage previews."""
    k = round(width / period)
    d, p = "", width / k
    for i in range(-1, k + 1):
        x = i * p + phase
        if not d:
            d = f"M{x:.2f} {base}"
        d += f"C{x + p * 0.22:.2f} {base + amp * 0.2:.2f} {x + p * 0.28:.2f} {base + amp} {x + p / 2:.2f} {base + amp}"
        d += f"C{x + p * 0.72:.2f} {base + amp} {x + p * 0.78:.2f} {base + amp * 0.2:.2f} {x + p:.2f} {base}"
    return d


SEA_LINE = 14


def sea_shape(depth, width=500, period=62.5, amp=5, phase=0, base=SEA_LINE - 3):
    return wave(period, width, amp, phase, base) + f"L{width + 80} {depth}L-80 {depth}Z"


def sea():
    depth = 640
    deep = dict(a=(0, 0), b=(0, depth), user=True)
    body = path(sea_shape(depth, phase=30, base=SEA_LINE - 7, amp=6),
                lin((0, "#79bce0"), (0.05, "#4c9bcc"), (1, "#2a6ea4"), **deep))
    body += path(sea_shape(depth), lin((0, SEA_TOP), (0.13, SEA_MID), (0.4, SEA_DEEP), (1, "#061d38"), **deep))
    art("sea/sea-back", 500, depth, body, anchor=(0, SEA_LINE), tile="x",
        use="`seagfx` behind the ramps and the player. Repeat across; anchor is the waterline")
    rnd = random.Random(5)
    body = path(sea_shape(depth), lin((0, "#4c9fd2", 0.5), (0.08, "#1f629a", 0.62), (0.3, "#103c67", 0.84),
                                      (1, "#061d38", 0.96), **deep))
    glint = ""
    for _ in range(9):
        x, y, w = rnd.uniform(20, 440), rnd.uniform(26, 78), rnd.uniform(16, 46)
        glint += path(f"M{x} {y}Q{x + w / 2} {y - 2.4} {x + w} {y}Q{x + w / 2} {y + 1.4} {x} {y}Z",
                      "#cfeeff", opacity=0.34 * (1 - (y - 20) / 80))
    body += glint + path(wave(62.5, 500, 5, 0, SEA_LINE - 3), stroke="#d3effb", stroke_width=1.6, opacity=0.85)
    art("sea/sea-front", 500, depth, body, anchor=(0, SEA_LINE), tile="x",
        use="Tinted water drawn over the ramps and the player, in step with sea-back")


# ---- ramps ------------------------------------------------------------------

# The slide surface, as rebuilt in `crates/core/src/ramp.rs` (TOP and RUN_OUT there).
TOP = [(0, 0), (280, 0), (295, 0.5), (305, 1.3), (315, 1.9), (325, 2.4), (335, 3.2), (345, 5.3), (355, 8.9),
       (365, 14), (375, 20.9), (385, 30), (388, 33)]
RUN_OUT = [(0, 0), (15.6, 12.9), (35.6, 25.35), (55.6, 35.15), (75.6, 42.5), (95.6, 48.1), (115.6, 51.9),
           (135.6, 54.2), (155.6, 55.5), (162.6, 55.6), (175.6, 55.3), (195.6, 53.9), (215.6, 51.7),
           (235.6, 48.6), (255.6, 44.8), (275.6, 40.5), (295.6, 35.6), (315.6, 30.5), (335.6, 25.1),
           (355.6, 19.7), (375.6, 14.3), (395.6, 8.8), (415.1, 3.5)]
# The pack's ramps are drawn at 2.875 px per image pixel; this is their snow at that size.
DRIFT = dict(thick=62, grain=30, icicles=0.3, bump=6, long=92, edge=2)


def along(table, left, right):
    """Surface function through the table, carrying on at the given slopes past its ends."""
    def surface(x):
        if x <= table[0][0]:
            return x, table[0][1] + (x - table[0][0]) * left
        for (x0, y0), (x1, y1) in zip(table, table[1:]):
            if x <= x1:
                return x, y0 + (y1 - y0) * (x - x0) / (x1 - x0)
        return x, table[-1][1] + (x - table[-1][0]) * right
    return surface


def ramps():
    use = "Ice below the picture is flat #d8f0f2. "
    top = along(TOP, 0, 1)
    body = path(poly([top(x) for x in range(-40, 430, 5)] + [(430, 260), (-40, 260)]), ICE)
    art("ramps/top", 388, 230, at(0, 12, body, snow(top, 388, 8, **DRIFT)), anchor=(0, 12),
        use="`gfxramp1`: flat start and corner; anchor is the left end of the surface. " + use)
    slope = lambda x: (x, x)
    body = path(poly([(-90, -90), (600, 600), (600, 760), (-90, 760)]), ICE)
    art("ramps/slope", 500, 680, at(0, 12, body, snow(slope, 500, 26, tile=True, pins=(150, 250, 300), **DRIFT)), anchor=(0, 12),
        tile="diagonal", use="`gfxramp2` redrawn sharp: repeat every (500, 500) down the 45 degree slope and crop "
        "the last one at the slope's right edge. " + use)
    out = along(RUN_OUT, 1, -0.27)
    body = path(poly([out(x) for x in range(-40, 416, 5)] + [out(415.1), (415.1, 360), (-40, 360)]), ICE)
    art("ramps/run-out", 430, 260, at(0, 12, body, snow(out, 415.1, 31, over=9, **DRIFT)), anchor=(0, 12),
        use="`gfxramp3` and `gfxramp4`: dip and lip; anchor is the joint with the slope. " + use)


# ---- effects ----------------------------------------------------------------


def drop(x, y, r, vx, vy):
    stretch = min(1.5, 1 + math.hypot(vx, vy) / 24)
    return ell(0, 0, r * stretch, r / stretch ** 0.5, "#fff", stroke="#8fcbe9", stroke_width=0.9,
               transform=f"translate({x:.2f} {y:.2f}) rotate({math.degrees(math.atan2(vy, vx)):.1f})")


def crown(cx, y0, half, tall, peaks, lean, bead):
    """Comic splash outline: concave sweeps up to pointed tips, each losing a bead of water."""
    count = len(peaks)
    root = lambda k: cx + (k / count * 2 - 1) * half
    d, beads = f"M{root(0) - 9:.2f} {y0 + 2:.2f}", ""
    prev = (root(0), y0 - tall * 0.1)
    d += f"Q{prev[0]:.2f} {y0:.2f} {prev[0]:.2f} {prev[1]:.2f}"
    for k, p in enumerate(peaks):
        u = (k + 0.5) / count * 2 - 1
        tip = (cx + u * half * lean, y0 - tall * p)
        nxt = (root(k + 1), y0 - tall * (0.1 if k == count - 1 else 0.2 + 0.18 * (1 - abs(u))))
        for frm, to in ((prev, tip), (tip, nxt)):
            low = frm if to is tip else to
            d += (f"Q{low[0] + (tip[0] - low[0]) * 0.5 + (cx + u * half - low[0]) * 0.35:.2f} "
                  f"{low[1] + (tip[1] - low[1]) * 0.36:.2f} {to[0]:.2f} {to[1]:.2f}")
        if bead:
            beads += ell(tip[0] + u * bead * 1.6, tip[1] - bead * 1.5, bead * 0.75, bead, "#fff",
                         stroke="#8fcbe9", stroke_width=0.9)
        prev = nxt
    d += f"Q{root(count):.2f} {y0:.2f} {root(count) + 9:.2f} {y0 + 2:.2f}Q{cx:.2f} {y0 + 9:.2f} {root(0) - 9:.2f} {y0 + 2:.2f}Z"
    return d, beads


def splash_frame(i):
    """Frame of 25. The water line is y = 170 in a 240 x 200 cell."""
    cx, y0, t, out = 120, 170, i / 24, ""
    for k, lag in enumerate((0.05, 0.2, 0.36)):
        q = max(0.0, t - lag)
        if q:
            o = max(0.0, 1 - q / 0.64)
            out += ell(cx, y0, 22 + q * 112, 3 + q * 8, "none", stroke="#e4f6ff", stroke_width=2.4 * o, opacity=o)
    for k in range(20):
        rnd = random.Random(60 + k)
        ang = math.radians(rnd.uniform(-160, -20))
        v, r, q = rnd.uniform(8, 14.5), rnd.uniform(1.6, 4.2), i - rnd.randint(1, 3)
        if q < 1:
            continue
        vx, vy = math.cos(ang) * v * 0.7, math.sin(ang) * v
        x, y = cx + vx * (q + 3), y0 + vy * q + 0.55 * q * q
        if y < y0 + 1:
            out += drop(x, y, r * (1 - 0.45 * t), vx, vy + 1.1 * q)
    if i < 16:
        rise = math.sin((i + 1.4) / 17.4 * math.pi) ** 0.85
        half, lean = 24 + 20 * min(1, i / 10), 1.0 + 0.95 * min(1, i / 13)
        bead = 2.6 * rise if 2 < i < 13 else 0
        far, _ = crown(cx, y0, half * 1.18, 100 * rise, (0.55, 0.9, 0.7, 1.0, 0.8, 0.5), lean * 1.05, 0)
        near, beads = crown(cx, y0, half, 88 * rise, (0.5, 0.82, 1.08, 0.72, 0.56), lean, bead)
        out += path(far, "#a9d9f0", stroke="#78bbdf", stroke_width=1.2, stroke_linejoin="round")
        out += path(near, lin((0, "#fff"), (0.65, "#fff"), (1, "#d5edf8")), stroke="#8fcbe9", stroke_width=1.2,
                    stroke_linejoin="round") + beads
    return out


def flame(i, w, h, seed):
    """Rocket exhaust from y = 0 down: shoulders at the nozzle, then a long tapering tongue."""
    rnd = random.Random(seed * 31 + i)
    out = ""
    for grow, tone, o in ((1.32, "#ffe94a", 0.45), (1.14, "#fff36b", 0.9), (0.82, "#fffbd0", 1), (0.5, "#fff", 1)):
        a, b = w / 2 * grow, h * (0.62 + 0.38 * grow / 1.32)
        j = lambda v: v * rnd.uniform(0.9, 1.1)
        r1, r2, tip = j(a), j(a), j(b)
        out += path(f"M{-a * 0.55:.2f} 0C{-r1 * 1.1:.2f} {h * 0.05:.2f} {-r1 * 1.15:.2f} {h * 0.2:.2f} {-r1 * 0.62:.2f} {h * 0.36:.2f}"
                    f"C{-r1 * 0.45:.2f} {h * 0.55:.2f} {-r1 * 0.2:.2f} {tip * 0.8:.2f} {rnd.uniform(-1, 1):.2f} {tip:.2f}"
                    f"C{r2 * 0.2:.2f} {tip * 0.8:.2f} {r2 * 0.45:.2f} {h * 0.55:.2f} {r2 * 0.62:.2f} {h * 0.36:.2f}"
                    f"C{r2 * 1.15:.2f} {h * 0.2:.2f} {r2 * 1.1:.2f} {h * 0.05:.2f} {a * 0.55:.2f} 0Z", tone, opacity=o)
    return out


def wide_flame(i):
    """The big rocket: one broad plume with three tongues."""
    out = ""
    for dx, w, h in ((-6.5, 11, 24), (6.5, 11, 24)):
        out += at(dx, 0, flame(i + int(dx > 0), w, h, 5))
    return out + flame(i, 19, 34, 9)


def spray_frame(i):
    """Snow kicked up behind the sliding penguin; the contact point is (84, 44)."""
    out = ""
    for k in range(26):
        rnd = random.Random(400 + k)
        life = 8
        q = (i + rnd.randint(0, 7)) % life + 0.4
        v, ang = rnd.uniform(5, 11), math.radians(rnd.uniform(182, 232))
        x, y = 82 + math.cos(ang) * v * q, 43 + math.sin(ang) * v * q * 0.7 + 0.34 * q * q
        r = rnd.uniform(2.4, 6.2) * (1 - q / life * 0.72)
        if y < 48 and x > 3:
            out += circ(x, y, r, "#fff", stroke="#cbd8de", stroke_width=0.7, opacity=1 - q / life * 0.6)
    return out


def puff_frame(i, count, seed, tone=("#ffffff", "#d3dade")):
    """Cloud of dust that bursts out, thins and fades, in a 260 x 200 cell."""
    t = (i + 0.6) / count
    fade = max(0.0, 1 - max(0, t - 0.4) / 0.6)
    go = 1 - (1 - t) ** 2.6
    puffs = []
    for k in range(26):
        rnd = random.Random(seed + k)
        ang, far = k * 2.39996, math.sqrt((k + 0.5) / 26)
        x = 130 + math.cos(ang) * 88 * far * go
        y = 112 + math.sin(ang) * 46 * far * go - 24 * t
        r = rnd.uniform(15, 25) * (1.15 - 0.45 * far) * (0.4 + 0.8 * go) * (1 - 0.6 * max(0, t - 0.4))
        puffs.append((x, y, r))
    under = "".join(circ(x, y + r * 0.14, r, tone[1]) for x, y, r in puffs)
    return g(under, *(circ(x, y - r * 0.1, r * 0.9, tone[0]) for x, y, r in puffs), opacity=fade)


def effects():
    sheet("effects/splash", 240, 200, 25, 5, splash_frame, 30, (120, 170),
          "`splashgfx`. Scale by 100 + speed / 3 percent, and set height to `speed` percent on landing")
    sheet("effects/jet-small", 28, 48, 4, 4, lambda i: at(14, 2, flame(i, 13, 38, 3)), 15, (14, 2),
          "`jet1mc` for rockets 2 and 3 (two of them, 6.8 apart, on rocket 3). Flicker 90-110% x 90-120%",
          loop=True)
    sheet("effects/jet-big", 56, 48, 4, 4, lambda i: at(28, 2, wide_flame(i)), 15, (28, 2),
          "`jet2mc` for rocket 4", loop=True)
    sheet("effects/slide-spray", 96, 52, 8, 4, spray_frame, 30, (84, 44),
          "Snow thrown up behind the penguin on the ramp; turn it with the slope", loop=True)
    sheet("effects/dust", 260, 200, 12, 4, lambda i: puff_frame(i, 12, 90), 15, (130, 108),
          "Door smoke in the intro, and snow dust where the penguin hits the iceberg")


def build():
    skies()
    clouds()
    sea()
    ramps()
    effects()
