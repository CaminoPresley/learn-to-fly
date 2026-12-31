"""Full-screen scenes: title, day intro, award screen, opening and ending."""
import math
import random

from lib import *
from lib import _flipper as flipper
from ui import BLUE, GREEN, GREY, WOOD, WOOD_DARK, WOOD_LINE, cap, keycap, pack, ramp_icon, slot, wood
from world import flame


def snowfield(horizon, seed=1, sky=("#a9cdee", "#d9eafa", "#ffffff")):
    """Bright polar plain under a hazy sky, after the capsule art."""
    rnd = random.Random(seed)
    out = rect(0, 0, 640, 480, lin((0, sky[0]), (0.6, sky[1]), (1, sky[2]), a=(0, 0), b=(0, horizon), user=True))
    ridge = [(-60 + i * 40, horizon - 8 - rnd.uniform(0, 14) * (1 + math.sin(i * 0.9 + seed))) for i in range(20)]
    out += path(poly(ridge + [(720, horizon + 20), (-60, horizon + 20)]), "#dbe8f1")
    out += rect(0, horizon, 640, 480 - horizon, lin((0, "#fff"), (0.45, "#f6f9fb"), (1, "#dfe7ec")))
    return out + path(f"M0 {horizon + 0.5}H640", stroke="#cddae3", stroke_width=1)


def dune(d, fill="#fff", edge="#d3dde4"):
    """Snow bank: `d` is its crest from the left to the right edge of the stage."""
    return path(d + "V500H-20Z", fill) + path(d, stroke=edge, stroke_width=1.4)


def title():
    body = snowfield(196, 3)
    body += dune("M-20 330C140 296 300 340 430 372C520 394 600 380 660 356", "#fdfeff")
    body += dune("M-20 420C120 392 250 430 380 446C500 460 590 440 660 424", "#e9f0f4", "#e0e9ee")
    body += dune("M-20 446C160 424 330 470 660 444", "#fff", "#eef3f6")
    art("title/background", 640, 480, body, place=(0, 0), use="Title screen backdrop; the logo and clouds go on top")
    button("title/button-play", 170, 54, "PLAY", 27, "Title: play; centre at (320, 424)", BLUE)
    button("title/button-erase", 132, 32, "ERASE DATA", 13, "Title: erase saved game; centre at (564, 456)", GREY)


def awards():
    body = snowfield(286, 5)
    colors = ("#e60000", "#ffd23c", "#00cfe8", "#2f9a35", "#8d5ab0")
    for y0, sag, off in ((70, 46, 0), (96, 58, 2)):
        q = lambda t: (t * 680 - 20, y0 + math.sin(t * math.pi * 2) ** 2 * sag * 0.6)
        body += path(smooth([q(i / 24) for i in range(25)]), stroke="#6d7f8c", stroke_width=1.4)
        for i in range(22):
            (x, y), (x2, y2) = q((i + 0.2) / 22), q((i + 0.82) / 22)
            body += path(f"M{x:.1f} {y:.1f}L{x2:.1f} {y2:.1f}L{(x + x2) / 2:.1f} {(y + y2) / 2 + 20:.1f}Z", colors[(i + off) % 5], stroke="#0003", stroke_width=0.6)
    rnd = random.Random(9)
    for row, (y, h, k) in enumerate(((372, 62, 11), (424, 82, 9), (492, 108, 7))):
        for i in range(k):
            x = (i + 0.5 + (0.0 if row % 2 else 0.28)) * 640 / k - 20 + rnd.uniform(-8, 8)
            up = rnd.random() < 0.6
            body += ell(x, y, h * 0.42, 5, "#9db2c0", opacity=0.5)
            body += penguin_front(x, y - (rnd.uniform(4, 14) if up else 0), h * rnd.uniform(0.9, 1.06), r=rnd.uniform(-5, 5),
                                  arms=rnd.uniform(105, 140) if up else rnd.uniform(5, 25), look=(rnd.uniform(-5, 5), -7))
    art("awards/background", 640, 480, body, place=(0, 0), use="Award screen: a cheering crowd; plaques cover its middle")


# ---- workshop ---------------------------------------------------------------


def ice_wall(w, h, seed, tone=("#d3e9f1", "#c5dfe9", "#dcf0f6"), line_c="#9fc3d1", bh=44):
    rnd = random.Random(seed)
    out = rect(0, 0, w, h, tone[0])
    for r in range(int(h / bh) + 1):
        x = -rnd.uniform(10, 70)
        while x < w:
            bw = rnd.uniform(70, 104)
            out += rect(x, r * bh, bw, bh, rnd.choice(tone), r=5, stroke=line_c, stroke_width=1.6)
            out += path(f"M{x + 7} {r * bh + 6}h{bw - 22}", stroke="#fff", stroke_width=2, stroke_linecap="round", opacity=0.65)
            x += bw
    return out


def shop():
    body = ice_wall(640, 480, 6)
    body += rect(0, 0, 640, 480, lin((0, "#0b3350", 0.22), (0.4, "#0b3350", 0), (1, "#0b3350", 0.12)))
    body += line(64, 0, 64, 42, "#3b4a55", 2) + path("M42 60Q44 42 64 42Q84 42 86 60Z", "#cc2a1f", stroke="#4a0d08", stroke_width=1.6)
    body += ell(64, 61, 13, 6, "#fff6c8") + path("M44 62L4 250H124L84 62Z", lin((0, "#fff3b0", 0.5), (1, "#fff3b0", 0)))
    body += rect(8, 178, 112, 9, WOOD, stroke=WOOD_LINE, stroke_width=1.6) + path("M22 187v14l12 -14M106 187v14l-12 -14", "none", stroke=WOOD_LINE, stroke_width=2.4)
    for x, y, r, c in ((14, 160, 0, "#7fb4e0"), (32, 160, 0, "#5b97cb"), (23, 143, 0, "#8fc1ea")):
        body += rect(x, y, 17, 17, c, r=8.5, stroke="#23425c", stroke_width=1.3) + path(f"M{x + 8.5} {y + 4.5}a4 4 0 1 1 -4 4", stroke="#23425c", stroke_width=1.2)
    body += rect(60, 146, 24, 32, "#c7d4dc", r=2, stroke="#33424c", stroke_width=1.4) + rect(60, 154, 24, 13, "#cc2a1f") + text(72, 163.8, "GLUE", 7, anchor="middle")
    body += pack("rockets/rocket-level-2", 92, 128, 20, 50, (396, 96, 232, 832))
    body += rect(14, 216, 92, 66, "#2f6d9e", stroke="#173d5c", stroke_width=1.4) + "".join(path(f"M{14 + i * 11.5} 216v66M14 {216 + i * 11}h92", stroke="#6aa3cd", stroke_width=0.5, opacity=0.6) for i in range(1, 6))
    body += path("M60 226L84 272H36ZM60 226V272M48 249H72", stroke="#fff", stroke_width=1.5, stroke_linejoin="round")
    for x, y in ((17, 219), (103, 219)):
        body += circ(x, y, 2, "#e63b2e")
    body += rect(0, 440, 640, 40, lin((0, "#b9d6e1"), (1, "#8fb7c7"))) + line(0, 440, 640, 440, "#7ba5b6", 1.6)
    body += ell(58, 462, 46, 6, "#5c8596", opacity=0.45)
    body += penguin(56, 460, 122, feet=[230, 370], look=(4, -6))
    body += path("M80 421L125 386", stroke="#5a3a1c", stroke_width=5, stroke_linecap="round") + path("M80 421L125 386", stroke="#a87443", stroke_width=2.6, stroke_linecap="round")
    body += at(56, 460, g(flipper(64), transform="translate(-48.98 -122) scale(0.14663)"))
    art("shop/background", 640, 480, body, place=(0, 0), use="Workshop behind the shop board; the board covers x > 128")


# ---- day intro and info boards ----------------------------------------------


def walk(i):
    a = i / 8 * math.tau
    step, lift = math.sin(a) * 78, max(0, math.cos(a))
    feet = [(334 - 40 + step, 816 - 46 * lift, -12 * lift), (334 + 40 - step, 816 - 46 * max(0, -math.cos(a)), -12 * max(0, -math.cos(a)))]
    return penguin(42, 88 - 2.2 * abs(math.cos(a)), 74, r=math.sin(a) * 4, feet=feet, flipper=12 + 16 * math.sin(a))


def ropes(w, top, x=52):
    return "".join(line(p, 0, p, top + 8, "#5f4a2c", 5, "butt") + line(p, 0, p, top + 8, "#c9a66b", 3, "butt")
                   + "".join(line(p - 1.4, y, p + 1.4, y + 3, "#8a6c3c", 0.9) for y in range(0, top + 4, 6)) for p in (x, w - x))


def info(name, use, heading, rows, tip):
    w, top, h = 440, 70, 440
    body = ropes(w, top) + wood(10, top, w - 20, h - top - 8, 6, len(heading), nails=True)
    body += rect(32, top + 24, w - 64, h - top - 58, "#fbf5e2", stroke="#8a6c3c", stroke_width=1.2) + rect(32, top + 24, w - 64, 40, "#e60000")
    body += text(w / 2, top + 52, heading, 21, anchor="middle")
    for i, (pic, head, sub) in enumerate(rows):
        y = top + 70 + i * 56
        body += at(84, y + 25, pic) + text(142, y + 22, head, 14.5, "#3a2a18") + text(142, y + 40, sub, 10, "#7a634a")
        if i < len(rows) - 1:
            body += line(46, y + 53, w - 46, y + 53, "#e3d6b4", 1.2)
    body += text(w / 2, h - 43, tip, 10, "#a3170d", anchor="middle") + cap(9, top, w - 18, len(name), 12)
    art(f"day/{name}", w, h, body, anchor=(w / 2, 0), place=(320, 0), use=use + " Drops from y = -440 to 0; a click or key lifts it away")


def day():
    body = snowfield(252, 8, ("#8fd0f0", "#bfe8f8", "#eefcff"))
    # The ramp waits in the distance.
    body += path("M430 256V150H452Q458 150 462 154L538 230Q556 246 580 240V256Z", ICE, stroke="#a9ccd6", stroke_width=1)
    body += path("M430 151H452Q458 151 462 155L538 231Q556 247 580 241", stroke="#fff", stroke_width=6, stroke_linecap="round", stroke_linejoin="round")
    body += path("M0 252H640V262H0Z", "#fff")
    body += dune("M-20 318C130 286 240 330 380 322C500 316 580 296 660 312", "#fbfdfe")
    body += dune("M-20 396C120 384 300 402 660 388", "#fff", "#d6e1e8")
    art("day/background", 640, 480, body, place=(0, 0), use="Day intro; six clouds drift in front of the sky, the penguin walks along y = 424")
    w, h = 190, 216
    body = ell(95, 205, 62, 8, "#a9bfcc", opacity=0.6)
    body += path("M84 60H106L108 204H82Z", WOOD_DARK, stroke=WOOD_LINE, stroke_width=1.8) + path("M89 70V198M98 90V200", stroke=WOOD_LINE, stroke_width=0.8, opacity=0.5)
    body += wood(10, 22, 170, 84, 3, 31) + cap(8, 21, 174, 19, 10)
    body += blob(95, 206, 76, 20, 12, fill="#fff", stroke="#c5d2da", stroke_width=1)
    art("day/sign", w, h, body, anchor=(95, 206), place=(330, 420), slots={"day": slot(95, 78, 32, color="#2c1a0b", align="center")},
        use="`Sign`: the day number is written on the boards, for example 'Day 12'")
    sheet("day/penguin-walk", 84, 96, 8, 8, walk, 15, (42, 90), "Waddling penguin, facing right", loop=True)

    arrows = keycap(-28, -14, "left") + keycap(2, -14, "right")
    info("board-1-basics", "`ib1`, day 1.", "HOW TO FLY", [
        (ramp_icon(-44, -28, 88, 56, 0.8), "Slide off the ramp", "The longer the drop, the faster you go"),
        (arrows, "Tilt with the arrow keys", "Or use A and D"),
        (g(circ(0, 0, 21, "#2f9a35", stroke="#17601c", stroke_width=2), circ(0, 0, 16.5, "none", stroke="#8fe07f", stroke_width=1.2), text(0, 10, "$", 28, anchor="middle")), "Earn research funds", "Go far, go high and stay up longer"),
        (pack("shop-icons/glider-level-3", -24, -24, 48, 48, (96, 96, 832, 832)), "Buy better gear", "Spend it all before the next flight"),
    ], "Click or press any key")
    curve = path("M-40 -14C-24 22 -2 22 12 0C20 -12 30 -16 40 -14", stroke="#1f7fc4", stroke_width=3, stroke_dasharray="5 5", stroke_linecap="round") + path("M34 -20L41 -14L34 -8", stroke="#1f7fc4", stroke_width=3, stroke_linecap="round", stroke_linejoin="round")
    limit = path("M-26 14A28 28 0 0 1 26 14", stroke="#3a3128", stroke_width=6) + path("M14 -10.5A28 28 0 0 1 26 14", stroke="#e60000", stroke_width=6) + line(0, 14, 17, -3, "#3a3128", 3.4) + circ(0, 14, 5, "#3a3128")
    info("board-2-glider", "`ib2`, once a glider is owned.", "YOUR FIRST GLIDER", [
        (pack("shop-icons/glider-level-2", -24, -24, 48, 48, (96, 100, 832, 823)), "Wings, more or less", "Forward speed now turns into lift"),
        (curve, "Dive, then pull up", "Trade height for speed and back again"),
        (limit, "Mind the red line", "Past the glider's limit, drag soars"),
        (arrows, "Small, smooth moves", "Climbing too steeply makes you stall"),
    ], "Click or press any key")
    burn = g(at(0, 12, flame(1, 14, 26, 3)), pack("rockets/rocket-level-2", -9, -28, 18, 44, (396, 96, 232, 832)), transform="rotate(52)")
    meter = pack("hud/fuel-meter-half", -5, -24, 10, 48, (462, 96, 99, 832))
    info("board-3-rocket", "`ib3`, once a rocket is owned.", "ROCKET POWER", [
        (keycap(-42, -14, "SPACE", 84), "Hold space to burn", "Let go to save fuel for later"),
        (burn, "It pushes where you point", "Nose up to climb, level to race"),
        (meter, "Watch the fuel meter", "Buy fuel capacity for a longer burn"),
        (curve, "Finish with a long glide", "Height is money in the bank"),
    ], "Click or press any key")


# ---- opening ----------------------------------------------------------------


def igloo(cx, base, w, h, seed=3):
    """Snow-block dome; the doorway is at the middle."""
    dome = f"M{cx - w / 2} {base}C{cx - w / 2} {base - h * 1.32} {cx + w / 2} {base - h * 1.32} {cx + w / 2} {base}Z"
    out = path(dome, lin((0, "#ffffff"), (0.6, "#e6f2f7"), (1, "#c3dbe5")), stroke="#7fa3b3", stroke_width=2)
    cp, rnd, rows = clip(path(dome, "#000")), random.Random(seed), ""
    k = 6
    for i in range(1, k):
        y = base - h * i / k
        rows += path(f"M{cx - w / 2 - 5} {y + 12}Q{cx} {y - 10} {cx + w / 2 + 5} {y + 12}", stroke="#a7c4d1", stroke_width=1.6)
    for i in range(k):
        y0, y1 = base - h * i / k, base - h * (i + 1) / k
        for j in range(9):
            x = cx - w / 2 + (j + (0.5 if i % 2 else 0) + rnd.uniform(-0.12, 0.12)) * w / 8
            tilt = (x - cx) * 0.06
            rows += line(x, y0 + 4, x - tilt * (i + 1) * 0.5, y1 + 4, "#a7c4d1", 1.6)
    return out + g(rows, clip_path=cp)


def arch(cx, base, w, h, fill, **kw):
    return path(f"M{cx - w / 2} {base}V{base - h + w / 2}A{w / 2} {w / 2} 0 0 1 {cx + w / 2} {base - h + w / 2}V{base}Z", fill, **kw)


def plank_door(w, h, cracked=False):
    out = arch(w / 2, h, w, h, WOOD, stroke=WOOD_LINE, stroke_width=2.4)
    out += "".join(line(w * i / 4, 8 if i == 2 else 18, w * i / 4, h - 1, WOOD_LINE, 1.4) for i in (1, 2, 3))
    out += rect(3, h * 0.36, w - 6, 8, WOOD_DARK, stroke=WOOD_LINE, stroke_width=1.2) + rect(3, h * 0.76, w - 6, 8, WOOD_DARK, stroke=WOOD_LINE, stroke_width=1.2)
    out += circ(w * 0.82, h * 0.58, 3.6, "#f5b52a", stroke="#5c4500")
    if cracked:
        out += path(f"M{w * 0.3} 6L{w * 0.45} {h * 0.3}L{w * 0.34} {h * 0.5}L{w * 0.56} {h * 0.72}L{w * 0.48} {h}", stroke="#2a180a", stroke_width=3, stroke_linejoin="round")
    return out


NIGHT = ("#0c1f4a", "#2a4f8f", "#7fa6d6")


def monitor_page():
    """The encyclopedia entry, 640 x 480 as seen full screen."""
    out = rect(0, 0, 640, 480, "#f6f8fa") + rect(0, 0, 640, 30, "#2e4a63")
    for i, c in enumerate(("#f2655a", "#f5bf4f", "#61c454")):
        out += circ(18 + i * 18, 15, 5.5, c)
    out += rect(82, 6, 440, 18, "#fff", r=9) + text(96, 19, "icepedia.aq/penguin", 10, "#5a6b78")
    out += rect(0, 30, 116, 450, "#e4ebf0") + at(58, 116, path("M-26 6L-16 -18L-4 -10L6 -32L18 -12L26 6Z", ICE, stroke="#3d6f8a", stroke_width=2, stroke_linejoin="round"))
    out += text(58, 140, "ICEPEDIA", 14, "#2b3f4d", anchor="middle") + text(58, 153, "The frozen encyclopedia", 6.4, "#5a6b78", anchor="middle")
    for i, s in enumerate(("Main page", "Fish of the day", "Random floe", "Current ice")):
        out += text(16, 188 + i * 20, s, 9, "#1f6fb5")
    out += text(136, 82, "Penguin", 34, "#1d2a33", SERIF) + line(136, 92, 620, 92, "#a9b7c1", 1.4, "butt")
    out += rect(456, 104, 164, 210, "#eef3f6", stroke="#a9b7c1") + rect(466, 126, 144, 122, "#bfe3f5") + rect(466, 220, 144, 28, "#fff")
    out += text(538, 119, "Penguin", 11, "#1d2a33", anchor="middle") + penguin(538, 236, 92, feet=[240, 360], flipper=6)
    for i, (a, b) in enumerate((("Swims", "Very well"), ("Walks", "Poorly"), ("Flies", "No"))):
        out += text(468, 266 + i * 18, a, 10, "#5a6b78") + text(608, 266 + i * 18, b, 10, "#a3170d" if b == "No" else "#1d2a33", anchor="end")
    say = lambda x, y, s, size=17: text(x, y, s, size, "#1d2a33", SERIF)
    out += say(136, 128, "Penguins are a group of aquatic birds") + say(136, 152, "living in the far south. They are") + say(136, 186, "flightless.", 28)
    rnd = random.Random(8)
    for i in range(15):
        y = 216 + i * 17
        wide = (296 if y < 330 else 470) * (0.55 if i in (4, 10) else rnd.uniform(0.9, 1))
        if i not in (5, 11):
            out += rect(136, y - 7, wide, 6, "#c3cdd5", r=3)
    return out


def interior():
    body = ice_wall(640, 480, 14, ("#a9c8dc", "#9dbfd5", "#b5d2e3"), "#7a9fb6", 56)
    body += rect(0, 0, 640, 480, lin((0, "#0c1f4a", 0.45), (0.5, "#0c1f4a", 0.12), (1, "#0c1f4a", 0.3)))
    body += circ(126, 130, 54, "#6d93ab") + circ(126, 130, 45, lin((0, NIGHT[0]), (1, NIGHT[1])), stroke="#4e7086", stroke_width=2)
    for x, y, r in ((104, 112, 1.6), (142, 104, 1.2), (150, 140, 1.8), (118, 146, 1.1), (130, 124, 1.3)):
        body += circ(x, y, r, "#fff")
    body += path("M126 85V175M81 130H171", stroke="#6d93ab", stroke_width=5)
    # Posters: everything that can fly.
    body += at(262, 122, rect(-42, -54, 84, 108, "#f4ead2", stroke="#6e5a3c", stroke_width=1.4) + path("M-28 6Q-14 -20 0 0Q14 -20 28 6Q13 -5 0 14Q-13 -5 -28 6Z", "#3a4a56") + text(0, 40, "BIRDS", 13, "#a3170d", anchor="middle"), r=-4)
    body += at(368, 108, rect(-46, -36, 92, 72, "#bfe3f5", stroke="#44697d", stroke_width=1.4) + path("M-34 8L-22 6L-30 -8H-24L-10 4L14 0L4 -18H11L28 -3Q38 -4 38 1Q38 6 28 7L10 10L2 24H-5L-2 11L-32 13Z", "#e60000", stroke="#5a0000", stroke_width=1, stroke_linejoin="round"), r=3)
    body += rect(0, 414, 640, 66, lin((0, "#8fb2c6"), (1, "#66899f"))) + line(0, 414, 640, 414, "#54778c", 2)
    body += ell(250, 446, 170, 20, "#a3392f") + ell(250, 446, 150, 15.5, "none", stroke="#e9c08a", stroke_width=3)
    # Desk and an old monitor, screen turned to the penguin.
    body += path("M372 318H640V336H372Z", WOOD, stroke=WOOD_LINE, stroke_width=2) + rect(392, 336, 16, 100, WOOD_DARK, stroke=WOOD_LINE, stroke_width=2) + rect(590, 336, 60, 100, WOOD_DARK, stroke=WOOD_LINE, stroke_width=2)
    body += path("M462 300H532L540 318H454Z", "#8e979c", stroke="#3b4348", stroke_width=2)
    body += path("M440 192L462 184L556 200Q568 204 568 216V276Q568 288 556 290L462 304L440 298Z", "#d5d2c4", stroke="#4b4a42", stroke_width=2, stroke_linejoin="round")
    body += path("M440 192L462 184V304L440 298Z", "#bcb9a9", stroke="#4b4a42", stroke_width=1.6, stroke_linejoin="round") + path("M444 202L458 197V291L444 286Z", "#e6f8ff", stroke="#4b4a42", stroke_width=1)
    body += path("M444 202L250 120V400L444 286Z", lin((0, "#dff6ff", 0), (1, "#dff6ff", 0.36), a=(0, 0), b=(1, 0)))
    body += path("M384 312H436L440 318H380Z", "#c4c1b2", stroke="#4b4a42", stroke_width=1.4)
    body += rect(590, 288, 34, 30, "#cfeefb", r=6, stroke="#5d8ea5", stroke_width=1.8, opacity=0.9) + path("M600 306q6 -6 12 0l5 -4v8l-5 -4q-6 6 -12 0Z", "#ff8a2a")
    body += rect(262, 392, 76, 14, "#7a4f28", r=4, stroke=WOOD_LINE, stroke_width=2) + path("M274 406L266 442M326 406L334 442", stroke=WOOD_LINE, stroke_width=5, stroke_linecap="round")
    return body


def intro():
    body = snowfield(300, 12, NIGHT)
    rnd = random.Random(3)
    for _ in range(60):
        body += circ(rnd.uniform(0, 640), rnd.uniform(0, 210), rnd.uniform(0.6, 1.5), "#fff", opacity=rnd.uniform(0.5, 1))
    body += path("M530 50A27 27 0 1 0 564 84A26 26 0 0 1 530 50Z", "#fff8dc")
    body += rect(0, 300, 640, 180, "#5f86b8", opacity=0.38) + dune("M-20 392C120 372 300 392 660 376", "#dbe7f4", "#b9cde2")
    body += ell(330, 394, 190, 13, "#7f9fc4", opacity=0.55) + igloo(320, 392, 330, 196)
    body += path("M250 392V336A70 70 0 0 1 390 336V392Z", "#d3e6ef", stroke="#7fa3b3", stroke_width=2) + path("M250 392V336A70 70 0 0 1 390 336V392", stroke="#fff", stroke_width=5, opacity=0.5)
    body += arch(320, 393, 92, 104, "#2b1a10") + arch(320, 393, 92, 104, rad((0, "#ffd98a", 0.75), (1, "#a35a1c", 0.2), c=(0.5, 0.8), r=0.8))
    body += circ(415, 282, 18, "#fff1b8", stroke="#7fa3b3", stroke_width=4) + path("M415 264V300M397 282H433", stroke="#7fa3b3", stroke_width=3)
    body += at(392, 200, rect(0, 0, 20, 26, "#c3dbe5", stroke="#7fa3b3", stroke_width=2))
    art("intro/igloo", 640, 480, body, place=(0, 0), use="Opening: home at night, doorway open. Cover it with intro/door until the penguin kicks it out")
    art("intro/door", 96, 108, at(2, 2, plank_door(92, 104)), anchor=(48, 106), place=(320, 393), use="Closed igloo door")
    art("intro/door-broken", 96, 108, at(2, 2, plank_door(92, 104, True)), anchor=(48, 54), use="The door once kicked: fly it towards the viewer, turning, in a burst of effects/dust")
    art("intro/room", 640, 480, interior(), place=(0, 0), use="Opening: inside, with an empty stool at (300, 392)")
    for mood, s in (("calm", "reading"), ("shock", "reads that penguins cannot fly"), ("angry", "makes up his mind")):
        body = penguin(70, 158, 148, feet=[(250, 806), (370, 806)], flipper={"calm": 22, "shock": 74, "angry": 40}[mood], mood=None if mood == "calm" else {"shock": "shock", "angry": "angry"}[mood], beak=26 if mood == "shock" else 0)
        art(f"intro/penguin-{mood}", 150, 170, body, anchor=(70, 162), place=(300, 392), use=f"Penguin on the stool: {s}")
        body = rect(0, 0, 640, 480, lin((0, "#17375f"), (1, "#0c1f3c"))) + circ(320, 260, 330, rad((0, "#8fd3f5", 0.55), (1, "#8fd3f5", 0)))
        body += penguin_front(320, 950, 900, mood=None if mood == "calm" else mood, feet=False, look=(0, 0))
        body += rect(0, 0, 640, 480, rad((0, "#000", 0), (0.6, "#000", 0), (1, "#000", 0.4), r=0.75))
        art(f"intro/face-{mood}", 640, 480, body, place=(0, 0), use=f"Close-up: {s}, lit by the screen")
    art("intro/screen", 640, 480, monitor_page() + rect(0, 0, 640, 480, rad((0, "#000", 0), (0.7, "#000", 0), (1, "#001a2c", 0.28), r=0.78)), place=(0, 0),
        use="The page on screen; zoom in on 'flightless.' at (200, 178)")
    d = "M8 14C40 6 90 10 124 7L126 37C90 41 40 36 6 40Z"
    art("intro/highlight", 134, 48, path(d, "#ffe600", opacity=0.45), anchor=(0, 24), place=(128, 176), use="Marker stroke over 'flightless.'; reveal from the left")
    w, h = 250, 176
    blobs = [(70, 74, 44), (120, 56, 50), (172, 66, 46), (196, 98, 34), (150, 108, 42), (94, 110, 42), (52, 98, 32)]
    outline = "".join(circ(x, y, r, "#fff", stroke="#26333d", stroke_width=5) for x, y, r in blobs + [(48, 144, 10), (28, 163, 6)])
    fill = "".join(circ(x, y, r, "#fff") for x, y, r in blobs)
    hero = at(126, 84, g(penguin(0, 34, 70, flipper=150), transform="rotate(80)"), path("M6 -27C-14 -40 -40 -30 -58 -42C-70 -46 -78 -34 -88 -36C-84 -20 -74 -8 -60 -8C-40 -8 -22 -18 2 -16Z", "#e60000", stroke="#7d0000", stroke_width=1.2, stroke_linejoin="round"))
    art("intro/thought", w, h, outline + fill + cloud(1, 178, 136, 0.42, "#a9cfe4") + cloud(1, 178, 134, 0.36, "#e3f1f8") + hero, anchor=(24, 168), use="Thought bubble: himself, flying. Tail starts at the anchor")


# ---- ending -----------------------------------------------------------------

BERG_LEFT = [(42, 0), (54, 70), (44, 150), (44, 212), (52, 244)]  # left face above the point of impact
BERG_LOW = [(52, 244), (40, 296), (18, 352), (6, 404), (14, 456), (4, 520)]
CRACK = [(52, 244), (84, 252), (124, 238), (140, 216), (168, 222), (196, 244), (224, 250), (240, 234), (262, 252), (300, 238)]


def berg_body(pts):
    fill = lin((0, "#c9e9ed"), (1, "#fbfefe"), a=(0, 0), b=(300, 0), user=True)
    return path(poly(pts), fill, stroke="#4e5a5e", stroke_width=1.6, stroke_linejoin="round")


def facets(seed, y0, y1):
    rnd, out = random.Random(seed), ""
    for _ in range(9):
        x, y, s = rnd.uniform(80, 270), rnd.uniform(y0, y1), rnd.uniform(16, 42)
        out += path(f"M{x} {y}l{s * 0.5} {-s}l{s * 0.6} {s * 0.7}l{-s * 0.35} {s * 0.55}Z", rnd.choice(["#fff", "#b9dfe6"]), opacity=0.35)
    return out


def cracks(i):
    """The split spreading from the point of impact; frame of 6."""
    t = (i + 1) / 6
    k = max(2, round(t * len(CRACK)))
    out = path(poly(CRACK[:k], False), stroke="#4a5558", stroke_width=1.6 + 1.6 * t, stroke_linejoin="round", stroke_linecap="round")
    branches = [[(84, 252), (104, 282), (96, 306), (118, 330)], [(66, 246), (62, 214), (76, 190), (70, 168)], [(140, 216), (152, 186), (144, 164)],
                [(196, 244), (206, 278), (228, 296)], [(58, 250), (60, 284), (48, 304)], [(224, 250), (236, 214), (256, 198)]]
    for j, b in enumerate(branches):
        need = (0.16, 0.16, 0.45, 0.66, 0.3, 0.8)[j]
        if t > need:
            m = min(len(b), 2 + int((t - need) * 6))
            out += path(poly(b[:m], False), stroke="#4a5558", stroke_width=1.6, stroke_linejoin="round", stroke_linecap="round")
    return out


def newspaper():
    w, h = 440, 400
    body = path(f"M6 8L{w - 10} 4L{w - 4} {h - 10}L10 {h - 4}Z", "#1b2a35", opacity=0.35, transform="translate(4 5)")
    body += path(f"M6 8L{w - 10} 4L{w - 4} {h - 10}L10 {h - 4}Z", "#f3ecd8", stroke="#8c8064", stroke_width=1.4)
    ink = "#231f18"
    body += text(w / 2, 48, "The Daily Krill", 38, ink, "UnifrakturCook", "middle")
    body += line(22, 58, w - 22, 58, ink, 1.4, "butt") + line(22, 74, w - 22, 74, ink, 0.8, "butt")
    body += text(24, 70, "Antarctica's only newspaper", 9, ink, SERIF) + text(w - 24, 70, "Price: one fish", 9, ink, SERIF, "end")
    body += text(w / 2, 114, "PENGUIN FLIES!", 38, ink, SERIF, "middle") + text(w / 2, 134, "Iceberg says it never saw him coming", 15, ink, SERIF, "middle")
    px, py, pw, ph = 24, 146, 226, 150
    scene = rect(0, 0, pw, ph, lin((0, "#8b8f90"), (1, "#dcdcd6")))
    scene += "".join(cloud(k, x, y, s, "#b9bbb9") for k, x, y, s in ((0, 44, 44, 0.42), (1, 124, 32, 0.36)))
    top = [(120, 62), (128, 20), (150, 8), (176, 14), (200, 2), (226, 10), (226, 66), (190, 58), (166, 70), (146, 56)]
    low = [(114, 86), (146, 76), (166, 88), (190, 78), (226, 86), (226, 150), (104, 150)]
    scene += at(8, -4, path(poly(top), "#f2f2ee", stroke="#3b3b38", stroke_width=1.4, stroke_linejoin="round"), r=5) + path(poly(low), "#e6e6e1", stroke="#3b3b38", stroke_width=1.4, stroke_linejoin="round")
    for x, y, r in ((104, 66, 7), (92, 88, 5), (112, 98, 6), (84, 58, 4), (126, 72, 5)):
        scene += at(x, y, path(f"M{-r} 0L0 {-r}L{r} {-r * 0.3}L{r * 0.5} {r}Z", "#f2f2ee", stroke="#3b3b38", stroke_width=1), r=x * 7)
    scene += rect(0, 124, pw, 26, "#55595b") + path("M0 124q14 5 28 0t28 0t28 0t28 0t28 0t28 0t28 0t30 0", stroke="#e8e8e4", stroke_width=1.6)
    scene += at(58, 74, path("M-44 2L-14 -7V9Z", "#fff", opacity=0.8) + g(penguin(0, 24, 48), transform="rotate(84)"))
    body += at(px, py, g(scene, clip_path=clip(rect(0, 0, pw, ph, "#000")))) + rect(px, py, pw, ph, "none", stroke=ink, stroke_width=1.2)
    body += text(px, py + ph + 13, "The moment of impact. Photo: a passing gull", 8.6, "#554c3c", SERIF)
    rnd = random.Random(6)

    def column(x, y, cw, rows):
        return "".join(rect(x, y + i * 7.2, cw * (rnd.uniform(0.9, 1) if (i + 1) % 6 else 0.6), 2.5, "#8f8672", r=1) for i in range(rows))

    body += rect(264, 146, 152, 92, "none", stroke=ink, stroke_width=1.6) + text(340, 166, "It only took him", 13, ink, SERIF, "middle") + column(264, 250, 152, 8)
    body += column(24, 322, 122, 8) + column(158, 322, 122, 8) + column(292, 322, 122, 8)
    comments = ["Slow and steady sinks the iceberg", "Persistence pays off, say experts", "Scientists rewrite the bird books", "Seals demand flying lessons", "Fastest bird on the ice, by far"]
    art("outro/newspaper", w, h, body, anchor=(w / 2, h / 2), place=(320, 212), comments=comments,
        slots={"days": slot(340, 200, 28, SERIF, "#a3170d", "center"), "comment": slot(340, 226, 9.6, SERIF, ink, "center")},
        use="`gameoverboard`: spins in after the crash. `comments` are frames 1 to 5 of `txt.comment`, from most days to fewest")


def outro():
    w, h = 680, 520
    body = rect(0, 0, w, h, lin((0, "#143a78"), (0.45, "#3f7fc4"), (0.75, "#f0b27a"), (1, "#f7d9a8")))
    rnd = random.Random(17)
    for _ in range(70):
        y, x, lw = rnd.uniform(0, h), rnd.uniform(-60, w - 60), rnd.uniform(120, 420)
        t = rnd.uniform(0.8, 3.4)
        body += path(f"M{x} {y}Q{x + lw * 0.8} {y - t} {x + lw} {y}Q{x + lw * 0.8} {y + t} {x} {y}Z", "#fff", opacity=rnd.uniform(0.1, 0.5))
    art("outro/rush", w, h, body, anchor=(0, 0), place=(-20, -20), use="`Outro1` backdrop, 20 px larger than the stage on every side so it can shake (up to 7.5 px)")
    art("outro/hero", 280, 250, at(140, 125, penguin(0, 118, 236, mood="angry", look=(5, 0)), r=90), anchor=(140, 125), place=(320, 240),
        use="Close-up of the last flight, already turned level. Dress it in the pack's harness, glider, rocket and flare as "
            "in play, 236 / 56 times larger")
    cone = ""
    for k in range(5):
        q = k / 4
        cone += path(f"M{300 - q * 26} 150C{250 - q * 30} {60 - q * 22} {150 - q * 20} {16 - q * 8} {40 - q * 30} {4}C{110 - q * 20} {90} {110 - q * 20} {210} {40 - q * 30} 296C{150 - q * 20} {284 + q * 8} {250 - q * 30} {240 + q * 22} {300 - q * 26} 150Z",
                     lin((0, "#fff", 0), (1, "#fff", 0.34), a=(0, 0), b=(1, 0)))
    art("outro/shock-cone", 320, 300, cone, anchor=(300, 150), use="Vapour cone as he breaks the sound barrier: put the tip just ahead of the beak, pulse scale and opacity")
    glow = ell(150, 110, 145, 104, rad((0, "#fff", 0.9), (0.35, "#ffc58a", 0.62), (0.7, "#ff7a3c", 0.3), (1, "#ff5a1c", 0)))
    art("outro/heat-glow", 300, 220, glow, anchor=(150, 110), use="Glow around the nose at full speed; add it over the hero with rising opacity")

    upper = BERG_LEFT + CRACK[1:] + [(300, 0)]
    lower = CRACK + [(300, 520)] + BERG_LOW[:0:-1]
    whole = BERG_LEFT + BERG_LOW[1:] + [(300, 520), (300, 0)]
    use = "`outro3anim`: "
    snowy = cap(38, 2, 290, 12, 15, icicles=0.2)
    shade = "Runs off the right edge of the stage. "
    art("outro/iceberg-whole", 300, 540, at(0, 14, berg_body(whole), g(facets(4, 40, 230) + facets(9, 280, 500), clip_path=clip(path(poly(whole), "#000"))), snowy),
        anchor=(52, 258), place=(394, 236), use=use + "the iceberg before the hit; the anchor is the point of impact. " + shade)
    upper = berg_body(upper) + g(facets(4, 40, 230), clip_path=clip(path(poly(upper), "#000")))
    art("outro/iceberg-top", 300, 540, at(0, 14, upper, cap(38, 2, 290, 12, 15, icicles=0.2)), anchor=(52, 258), place=(394, 236),
        use=use + "upper half, which tips back and slides into the sea. " + shade)
    lower = berg_body(lower) + g(facets(9, 280, 500), clip_path=clip(path(poly(lower), "#000")))
    art("outro/iceberg-bottom", 300, 540, at(0, 14, lower), anchor=(52, 258), place=(394, 236), use=use + "lower half, which sinks. " + shade)
    sheet("outro/iceberg-cracks", 300, 540, 6, 6, lambda i: at(0, 14, cracks(i)), 15, (52, 258), use + "split spreading over the whole iceberg; ends on the line between the halves", place=(394, 236))
    far = at(0, 0, path(poly([(6, 96), (18, 52), (34, 44), (48, 14), (70, 22), (92, 4), (116, 30), (134, 36), (154, 96)]), lin((0, "#fff"), (1, "#b5d7e3")), stroke="#7fa3b3", stroke_width=1.2, stroke_linejoin="round")
             + path("M48 14L56 48L44 70L52 96M92 4L98 40L84 62L96 96M116 30L112 60L124 96", stroke="#a9ccd8", stroke_width=1.4))
    art("outro/iceberg-far", 160, 98, far, anchor=(80, 96), use="`Outro2`: the iceberg on the horizon, growing as he closes in; stand it 4 px below the sea line, behind sea-back")
    burst = ""
    for r, tone in ((92, "#b9e4f3"), (68, "#ffffff")):
        rnd = random.Random(int(r))
        pts = []
        for i in range(32):
            q = r * (rnd.uniform(0.86, 1.05) if i % 2 else rnd.uniform(0.5, 0.62))
            pts.append((100 + math.cos(i * math.tau / 32) * q, 100 + math.sin(i * math.tau / 32) * q))
        burst += path(poly(pts), tone, stroke="#4e8fae", stroke_width=1.6, stroke_linejoin="round")
    art("outro/impact", 200, 200, burst, anchor=(100, 100), place=(394, 236), use="Flash at the point of impact for 3 to 5 ticks, with effects/dust and the pack's debris")
    newspaper()
    art("outro/the-end", 400, 90, label(200, 64, "THE END", 60, "#fff", "#0f4f86", 9, anchor="middle"), anchor=(200, 45), place=(320, 240), use="Closing title")
    button("outro/button-menu", 178, 40, "MAIN MENU", 15, "`btn1` under the newspaper; centre at (222, 448)", BLUE)
    button("outro/button-continue", 178, 40, "KEEP PLAYING", 15, "`btn2` under the newspaper; centre at (418, 448)", GREEN)


def build():
    title()
    awards()
    shop()
    day()
    intro()
    outro()
