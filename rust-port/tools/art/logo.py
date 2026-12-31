"""The title logo: block letters extruded in perspective, then dusted with snow."""
import math
import random

from lib import *

S = 0.27  # stem width; letters are 1 high


def arc(cx, cy, rx, ry, a0, a1, k=22):
    return [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / k)),
             cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / k))) for i in range(k + 1)]


# Outer outline, holes, and the flat tops where snow settles as (x0, x1, y).
GLYPHS = {
    "L": (0.72, [(0, 0), (S, 0), (S, 0.75), (0.72, 0.75), (0.72, 1), (0, 1)], [], [(0, S, 0), (S, 0.72, 0.75)]),
    "E": (0.74, [(0, 0), (0.74, 0), (0.74, 0.23), (S, 0.23), (S, 0.385), (0.68, 0.385), (0.68, 0.6), (S, 0.6),
                 (S, 0.77), (0.74, 0.77), (0.74, 1), (0, 1)], [], [(0, 0.74, 0), (S, 0.74, 0.77)]),
    "F": (0.72, [(0, 0), (0.72, 0), (0.72, 0.24), (S, 0.24), (S, 0.42), (0.65, 0.42), (0.65, 0.65), (S, 0.65),
                 (S, 1), (0, 1)], [], [(0, 0.72, 0), (S, 0.65, 0.42)]),
    "A": (0.96, [(0.33, 0), (0.63, 0), (0.96, 1), (0.68, 1), (0.625, 0.8), (0.335, 0.8), (0.28, 1), (0, 1)],
          [[(0.48, 0.27), (0.395, 0.58), (0.565, 0.58)]], [(0.33, 0.63, 0)]),
    "R": (0.86, [(0, 0), (0.46, 0)] + arc(0.46, 0.325, 0.35, 0.325, -90, 62)[1:] + [(0.86, 1), (0.55, 1), (0.36, 0.67),
                 (S, 0.67), (S, 1), (0, 1)],
          [[(S, 0.215), (0.43, 0.215)] + arc(0.43, 0.335, 0.115, 0.12, -90, 90, 10)[1:] + [(S, 0.455)]],
          [(0, 0.52, 0)]),
    "N": (0.86, [(0, 0), (0.27, 0), (0.6, 0.53), (0.6, 0), (0.86, 0), (0.86, 1), (0.6, 1), (0.26, 0.45), (0.26, 1), (0, 1)],
          [], [(0, 0.27, 0), (0.6, 0.86, 0)]),
    "T": (0.8, [(0, 0), (0.8, 0), (0.8, 0.245), (0.535, 0.245), (0.535, 1), (0.265, 1), (0.265, 0.245), (0, 0.245)],
          [], [(0, 0.8, 0)]),
    "O": (0.98, arc(0.49, 0.5, 0.49, 0.5, 0, 360, 56)[:-1], [arc(0.49, 0.5, 0.31, 0.32, 0, 360, 56)[:-1]], []),
    "Y": (0.96, [(0, 0), (0.31, 0), (0.48, 0.33), (0.65, 0), (0.96, 0), (0.615, 0.6), (0.615, 1), (0.345, 1), (0.345, 0.6)],
          [], [(0, 0.31, 0), (0.65, 0.96, 0)]),
}

DEPTH = 0.62


class Camera:
    def __init__(self, yaw, dist, height, focal, cx, cy, pivot):
        self.c, self.s = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
        self.dist, self.height, self.f, self.cx, self.cy, self.pivot = dist, height, focal, cx, cy, pivot

    def __call__(self, x, y, z):
        """World to stage: x right, y down from the ground, z away from the viewer."""
        x -= self.pivot
        wx, wz = x * self.c + z * self.s, -x * self.s + z * self.c + self.dist
        k = self.f / wz
        return self.cx + wx * k, self.cy + (y + self.height) * k

    def faces(self, quad):
        """True when the projected quad winds clockwise, which is towards the viewer."""
        return sum(quad[i][0] * quad[(i + 1) % 4][1] - quad[(i + 1) % 4][0] * quad[i][1] for i in range(4)) > 0


CAM = Camera(yaw=30, dist=6.0, height=1.72, focal=672, cx=280, cy=100, pivot=2.35)


def snowbank(cam, x0, x1, y, seed, drip=0.12):
    """Snow over a flat top, from the back edge to a dripping lip on the front face."""
    rnd = random.Random(seed)
    k = max(4, round((x1 - x0) / 0.08))
    xs = [x0 - 0.03 + (x1 - x0 + 0.06) * i / k for i in range(k + 1)]
    lip = [cam(x, y + drip * (0.3 if i in (0, k) else rnd.choice([0.4, 0.6, 0.85, 1.5])), -0.012)
           for i, x in enumerate(xs)]
    # Seen from above the bank reaches the back edge; seen edge-on it is a rounded heap.
    above = y + cam.height > 0.15
    z, lift = (DEPTH * 0.95, 0.05) if above else (DEPTH * 0.2, 0.075)
    crown = [cam(x, y - lift * rnd.uniform(0.85, 1.6) * (0.55 if i in (0, k) else 1), z) for i, x in enumerate(xs)]
    left, right = cam(xs[0] - 0.035, y - 0.02, z * 0.45), cam(xs[-1] + 0.045, y - 0.02, z * 0.55)
    pts = lip + [right] + crown[::-1] + [left]
    top, low = min(p[1] for p in pts), max(p[1] for p in pts)
    fill = lin((0, "#fff"), (0.5, "#fdfdfd"), (1, "#d5dade"), a=(0, top), b=(0, low), user=True)
    return path(smooth(pts, True, 1.05), fill, stroke="#5c5f63", stroke_width=0.9, stroke_linejoin="round")


def letter(cam, ch, x, y, hue, seed, cap=True):
    width, outer, holes, tops = GLYPHS[ch]
    face, side, under, edge = hue
    out, quads = "", []
    for contour in [outer] + holes:
        area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(contour, contour[1:] + contour[:1]))
        ring = contour if (area > 0) == (contour is outer) else contour[::-1]
        curved = len(ring) > 20
        for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1]):
            q = [cam(x + ax, y + ay, 0), cam(x + ax, y + ay, DEPTH), cam(x + bx, y + by, DEPTH), cam(x + bx, y + by, 0)]
            if cam.faces(q):
                far = -((ax + bx) / 2) * cam.s
                nx, ny = by - ay, ax - bx
                quads.append((far, ay + by, q, under if ny / math.hypot(nx, ny) > 0.6 else side, curved))
    # Right-hand faces overlap the ones to their left, and lower ledges those above.
    for _, _, q, tone, curved in sorted(quads, key=lambda v: (-v[0], v[1])):
        out += path(poly(q), tone, stroke=tone if curved else edge, stroke_width=0.6 if curved else 0.8,
                    stroke_linejoin="round")
    d = "".join(poly([cam(x + px, y + py, 0) for px, py in c]) for c in [outer] + holes)
    out += path(d, face, fill_rule="evenodd", stroke=edge, stroke_width=0.9, stroke_linejoin="round")
    if cap:
        for i, (a, b, ty) in enumerate(tops):
            out += snowbank(cam, x + a, x + b, y + ty, seed + i * 17, 0.12 if ty == 0 else 0.07)
    return out


RED = (LOGO_RED, LOGO_RED_DARK, "#7d0000", "#3d0000")
CYAN = (LOGO_CYAN, LOGO_CYAN_DARK, "#008799", "#04414a")
GAP = 0.085


def word(cam, chars, x, y, hue, seed, plain=()):
    out = ""
    for i, ch in enumerate(chars):
        out += letter(cam, ch, x, y, hue, seed + i * 5, i not in plain)
        x += GLYPHS[ch][0] + GAP
    return out, x


def shadow(cam, x0, x1, tall):
    """Soft shadow cast to the right on the snow."""
    pts = [cam(x0, 0, 0), cam(x1, 0, 0), cam(x1 + tall * 0.62, 0, DEPTH + tall * 0.42),
           cam(x0 + tall * 0.62, 0, DEPTH + tall * 0.42), cam(x0, 0, DEPTH)]
    return path(poly(pts), lin((0, "#8e979f", 0.05), (1, "#6d7880", 0.62)), filter=blur(3))


def logo_parts(cam=CAM):
    learn, learn_end = word(cam, "LEARN", 0, -2.03, RED, 3)
    to, x = word(cam, "TO", 0.0, -1, RED, 41)
    fly_x = x + 0.17
    fly, fly_end = word(cam, "FLY", fly_x, -1, CYAN, 77)
    ox, oy = cam(GLYPHS["T"][0] + GAP + 0.49, -0.42, 0)
    ox0 = cam(GLYPHS["T"][0] + GAP, -0.5, 0)[0]
    size = (ox - ox0) * 1.86
    # The penguin looks out of the O, tipped on its side as in the capsule art.
    to += at(ox, oy, penguin_front(0, size * 0.42, size, feet=False), r=-68)
    feet = "".join(ground_snow(cam, a, b, s) for a, b, s in
                   [(0.1, 0.72, 5), (0.98, 1.72, 6), (fly_x - 0.05, fly_x + 0.5, 7), (fly_x + 0.78, fly_x + 1.66, 8),
                    (fly_x + 1.86, fly_x + 2.42, 9)])
    return {"shadow": shadow(cam, 0.1, fly_end - 0.3, 1.7), "to": to, "fly": fly, "learn": learn, "feet": feet}


def ground_snow(cam, x0, x1, seed):
    """Drift banked up against the foot of a letter."""
    rnd = random.Random(seed)
    k = 7
    xs = [x0 + (x1 - x0) * i / k for i in range(k + 1)]
    top = [cam(x, -rnd.uniform(0.05, 0.13) * (0.3 if i in (0, k) else 1), -0.03) for i, x in enumerate(xs)]
    low = [cam(x, 0.02, -0.1 - rnd.uniform(0, 0.09)) for x in xs]
    pts = top + low[::-1]
    return path(smooth(pts, True), lin((0, "#fff"), (1, "#e3e8eb")), stroke="#a9b2b8", stroke_width=0.9)


def build():
    order = ["shadow", "learn", "to", "fly", "feet"]
    p = logo_parts()
    use = "Title logo"
    art("title/logo", 640, 400, *[p[k] for k in order], use=f"{use}, complete; place at (0, 0)")
    for part, keys in (("learn", ["learn"]), ("to", ["to"]), ("fly", ["fly"]), ("ground", ["shadow", "feet"])):
        p = logo_parts()
        art(f"title/logo-{part}", 640, 400, *[p[k] for k in keys],
            use=f"{use} in pieces for an entrance: draw ground, learn, to, fly in that order, each at (0, 0)")
