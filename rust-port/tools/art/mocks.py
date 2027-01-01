"""Composed screens, built only from the finished PNGs and the numbers in index.json, to check that
the pieces fit. They are written next to the contact sheets and are not game assets."""
import lib
from lib import *

PNG = ""  # absolute path of assets/art, set by build.py
BY_NAME = {}


def put(name, x=None, y=None, r=0, s=1.0, frame=0, crop=None, **kw):
    """Places an image by its anchor; without a position, at its `place`."""
    a = BY_NAME[name]
    if x is None:
        x, y = a["place"]
    ax, ay = a["anchor"]
    f = a.get("frames")
    w, h = f["size"] if f else (a["w"], a["h"])
    fx, fy = (frame % f["cols"] * w, frame // f["cols"] * h) if f else (0, 0)
    img = el("image", x=-fx, y=-fy, width=a["w"], height=a["h"], href=f"{PNG}/{name}.png")
    if f or crop:
        img = g(img, clip_path=clip(rect(0, 0, crop[0] if crop else w, crop[1] if crop else h, "#000")))
    return at(x, y, g(img, transform=f"translate({-ax} {-ay})"), r=r, s=s, **kw)


def origin(name):
    a = BY_NAME[name]
    return a["place"][0] - a["anchor"][0], a["place"][1] - a["anchor"][1]


def write(name, key, value):
    s = BY_NAME[name]["slots"][key]
    ox, oy = origin(name)
    anchor = {"left": "start", "right": "end", "center": "middle"}[s["align"]]
    return text(ox + s["at"][0], oy + s["at"][1], value, s["size"], s["color"], s["font"], anchor)


def packed(name, crop, x, y, w, h, **kw):
    k = min(w / crop[2], h / crop[3])
    return el("image", x=x + (w - crop[2] * k) / 2 - crop[0] * k, y=y + (h - crop[3] * k) / 2 - crop[1] * k,
              width=1024 * k, height=1024 * k, href=f"{PNG}/{name}.png", **kw)


PEN = (178, 96, 668, 832)
AW = (96, 257, 832, 509)


def flyer(x, y, r, glider=0, rocket=0, frame=0, s=1.0, hero=False):
    """The player as the pack draws it, upright then turned. Sizes are the index's estimates."""
    out = ""
    if rocket:
        crop = {2: (396, 96, 232, 832), 3: (345, 96, 334, 832), 4: (317, 96, 389, 832)}[rocket]
        h = {2: 54, 3: 54, 4: 66}[rocket]
        w = h * crop[2] / crop[3]
        out += put("effects/jet-big" if rocket == 4 else "effects/jet-small", -24, h / 2 - 4, frame=frame)
        out += packed(f"rockets/rocket-level-{rocket}", crop, -24 - w / 2, -h / 2 - 2, w, h)
    out += put("outro/hero", 0, 0, r=-90, s=56 / 236) if hero else packed("player/penguin", PEN, -22.5, -28, 45, 56)
    if glider:
        crop = {2: (444, 96, 135, 832), 3: (439, 96, 146, 832), 4: (392, 96, 240, 832)}[glider]
        out += packed("player/harness", (96, 97, 832, 829), -21, -15, 44, 44)
        out += packed(f"gliders/glider-level-{glider}", crop, -34, -52, 104 * crop[2] / crop[3], 104)
    return at(x, y, out, r=r, s=s)


def sea(y):
    return "".join(put("sea/sea-back", x, y) for x in (-120, 380)), "".join(put("sea/sea-front", x, y) for x in (-120, 380))


def flight(sky, player, sea_y=None, extra="", hud="", clouds=((1, 110, 90, 1), (2, 420, 60, 1.1), (3, 560, 250, 0.9))):
    back, front = sea(sea_y) if sea_y else ("", "")
    names = [k for k in BY_NAME if k.startswith("sky/sky-")]
    return (put(names[sky], 0, 0) + (put("sky/stars", 0, 0) if sky > 3 else "")
            + "".join(put(f"clouds/cloud-{k}", x, y, s=s, opacity=0.9) for k, x, y, s in clouds) + back + extra + player + front + hud)


def ramp_scene():
    """5 ft ramp with the camera part of the way down."""
    dx, dy = 40, -40
    ice = rect(-300, 420 + dy, 388 + dx, 400, "#d8f0f2") + rect(336 + dx, 720 + dy, 416, 200, "#d8f0f2")
    r = ice + put("ramps/top", -300 + dx, 200 + dy) + put("ramps/slope", 88 + dx, 233 + dy, crop=(248.5, 680)) + put("ramps/run-out", 336.5 + dx, 481.5 + dy)
    return flight(0, put("effects/slide-spray", 180 + dx, 316 + dy, r=45, frame=4) + flyer(204 + dx, 316 + dy, 135), extra=r, clouds=((1, 520, 90, 1),))


def hud_basic():
    a = BY_NAME["hud/basic-panel"]
    ox, oy = origin("hud/basic-panel")
    out = put("hud/basic-panel")
    for k, frame in (("speed", 150), ("altitude", 60)):
        hx, hy = a["hubs"][k]
        out += put("hud/basic-needle", ox + hx, oy + hy, r=-130 + 260 * frame / 200)
    return out


def hud_altimeter():
    a = BY_NAME["hud/altimeter-panel"]
    ox, oy = origin("hud/altimeter-panel")
    (sx, sy), (hx, hy) = a["hubs"]["speed"], a["hubs"]["altitude"]
    f = 282  # 235 ft
    return (put("hud/altimeter-panel") + put("hud/altimeter-needle", ox + sx, oy + sy, r=-130 + 260 * 120 / 200)
            + put("hud/altimeter-short-hand", ox + hx, oy + hy, r=0.3 * f) + put("hud/altimeter-long-hand", ox + hx, oy + hy, r=3 * f))


def hud_digital():
    p = "hud/digital-panel"
    ox, oy = origin(p)
    out = put(p) + put("hud/digital-speed-bar", crop=(194 * 150 / 225, 20))
    for k, v in (("speed", "150"), ("altitude", "612.4"), ("distance", "3208"), ("resistance", "12%")):
        out += write(p, k, v)
    return out + "".join(put("hud/wind-arrow", ox + 290 - i * 14, oy + 76, opacity=1 - i * 0.3) for i in range(3))


def shop():
    b = BY_NAME["shop/board"]
    ox, oy = b["place"]
    out = put("shop/background", 0, 0) + put("shop/board") + put("shop/fuel-row") + put("shop/ready-over")
    for key, own, afford, hover in (("ramp_height", 5, 8, 0), ("ramp_acceleration", 4, 6, 6), ("air_resistance", 2, 7, 0), ("fuel_capacity", 1, 3, 0)):
        x, y, w, h = b["bars"][key]
        out += put("shop/bar-affordable", ox + x, oy + y, crop=(25 * afford, h))
        if hover:
            out += put("shop/bar-hover", ox + x, oy + y, crop=(25 * hover, h))
        out += put("shop/bar-owned", ox + x, oy + y, crop=(25 * own, h))
    from ui import ICON
    for key, own, hover in (("glider", 2, 1), ("rocket", 1, None)):
        x, y, w, h = b["cards"][key]
        for i in range(own):
            out += put("shop/card-owned", ox + x + 90 * i, oy + y) + packed(f"shop-icons/{key}-level-{i + 2}", ICON[f"{key}-level-{i + 2}"], ox + x + 90 * i + 14, oy + y + 6, 62, 62)
        if hover is not None:
            out += put("shop/card-hover", ox + x + 90 * (hover + 1), oy + y)
    return out + write("shop/board", "funds", "$12,480") + write("shop/board", "cost", "$5,000") + write("shop/board", "hint", b["hints"][5]) + write("shop/board", "day", "14")


def results():
    out = flight(0, flyer(300, 396, 90, 2), 400) + put("results/board")
    for k, v in (("distance", "$164"), ("altitude", "$48"), ("duration", "X1.4"), ("total", "$297")):
        out += write("results/board", k, v)
    return out


def awards(key="speed"):
    n = f"awards/plaque-{key}"
    ox, oy = origin(n)
    x, y, w, h = BY_NAME[n]["icon"]
    return (put("awards/background", 0, 0) + put(n) + packed(f"achievement-icons/{key}-earned", AW, ox + x, oy + y, w, h)
            + write(n, "reward", "500 $") + put("awards/cash-panel") + write("awards/cash-panel", "cash", "12980 $"))


def stage(chosen, preview, locked=False):
    crop = (96, 264, 832, 496) if preview != 50 else (96, 261, 832, 496)
    out = packed(f"stage-select/ramp-{preview}-ft", crop, 0, 98.5, 640, 381.5) + put("clouds/cloud-1", 470, 210, s=0.8, opacity=0.9)
    goals = {5: ("Travel 40 feet", "Fly up to 10 feet", "Reach 45 mph", "Glide for 5 seconds"), 50: ("Travel 4000 feet", "Fly up to 225 feet", "Reach 225 mph", "Glide for 35 seconds")}[preview]
    for i, (k, s) in enumerate(zip(("distance", "altitude", "speed", "duration"), goals)):
        y = 122 + i * 62
        done = i in (0, 2)
        out += packed(f"achievement-icons/{k}-{'earned' if done else 'pending'}", AW, 13, y, 50, 31) + text(70, y + 12.5, s, 13, "#2b2b2b")
        out += put("stage/completed", 70, y + 14) if done else text(70, y + 28, "( 25$ )", 12, "#666")
    if preview == 50 and not locked:
        out += put("stage/ending-earned")
    if locked:
        out += rect(0, 98.5, 640, 382, "#000", opacity=0.7) + put("stage/padlock") + text(320, 340, "( Complete 14 achievements to unlock )", 15, anchor="middle")
    out += put("stage/top-bar")
    x, y = BY_NAME[f"stage/button-{[5, 10, 20, 35, 50][chosen]}-up"]["place"]
    out += put("stage/button-glow", x, y)
    for i, ft in enumerate((5, 10, 20, 35, 50)):
        state = "over" if i == chosen else "up"
        out += put(f"stage/button-{ft}-{state}")
        if locked and i > 1:
            out += put("stage/button-locked", *BY_NAME[f"stage/button-{ft}-up"]["place"])
    return out


def options(confirm=False):
    a = BY_NAME["options/panel"]
    ox, oy = origin("options/panel")
    out = flight(1, flyer(260, 200, 80, 3, 3), None, hud=hud_altimeter()) + put("options/panel")
    out += put("options/row-highlight", ox + 8, oy + a["rows"]["show_controls"][1])
    for k, n in (("quality", "quality-high"), ("skip_cutscenes", "check-off"), ("show_controls", "check-on"), ("mute", "check-off")):
        out += put(f"options/{n}", ox + 200, oy + a["rows"][k][1] + 14)
    out += put("options/button-back-up", ox + a["back"][0], oy + a["back"][1])
    if confirm:
        c = BY_NAME["options/confirm"]
        out += put("options/confirm", 115, 480) + "".join(put(f"common/button-{k}-up", 8 + x, 368 + y) for k, (x, y) in c["buttons"].items())
    return out


def erase():
    a = BY_NAME["erase/panel"]
    ox, oy = origin("erase/panel")
    return put("title/background", 0, 0) + put("erase/panel") + "".join(put(f"common/button-{k}-{'over' if k == 'no' else 'up'}", ox + x, oy + y) for k, (x, y) in a["buttons"].items())


def story():
    day = put("day/background", 0, 0) + put("clouds/cloud-2", 120, 90, s=0.8) + put("clouds/cloud-1", 330, 60, s=0.7)
    yield "day", day + put("day/sign") + write("day/sign", "day", "Day 12") + put("day/penguin-walk", 190, 424, frame=1)
    for n in ("board-1-basics", "board-2-glider", "board-3-rocket"):
        yield n, day + put("day/sign") + put(f"day/{n}")
    yield "intro-igloo", put("intro/igloo", 0, 0) + put("intro/door")
    yield "intro-door", put("intro/igloo", 0, 0) + put("effects/dust", 320, 360, s=1.3, frame=4) + put("intro/door-broken", 210, 300, r=-40, s=1.3) + put("day/penguin-walk", 330, 410, s=1.1, frame=2)
    yield "intro-room", put("intro/room", 0, 0) + put("intro/penguin-shock")
    yield "intro-screen", put("intro/screen", 0, 0) + put("intro/highlight") + put("common/button-skip-up", 586, 456)
    yield "intro-room-angry", put("intro/room", 0, 0) + put("intro/penguin-angry") + put("intro/thought", 340, 260)
    for m in ("calm", "shock", "angry"):
        yield f"intro-face-{m}", put(f"intro/face-{m}", 0, 0)
    yield "outro-1", put("outro/rush") + put("outro/shock-cone", 580, 236, s=1.7, opacity=0.8) + flyer(310, 270, 84, 4, 4, s=236 / 56, hero=True) + put("outro/heat-glow", 450, 270, opacity=0.6)
    back, front = sea(400)
    names = [k for k in BY_NAME if k.startswith("sky/sky-")]
    yield "outro-2", put(names[0], 0, 0) + put("outro/iceberg-far", 540, 404) + put("clouds/cloud-1", 200, 80) + back + front + flyer(170, 230, 92, 4, 4)
    back, front = sea(420)
    yield "outro-3-hit", put(names[0], 0, 0) + put("clouds/cloud-3", 160, 90) + back + put("outro/iceberg-whole") + put("outro/iceberg-cracks", frame=5) + put("outro/impact") + front
    yield "outro-3-split", put(names[0], 0, 0) + put("clouds/cloud-3", 160, 90) + back + put("outro/iceberg-bottom", 394, 262) + put("outro/iceberg-top", 420, 214, r=9) + front
    dim = put(names[0], 0, 0) + put("outro/iceberg-bottom", 394, 380) + back + front + rect(0, 0, 640, 480, "#001a2c", opacity=0.45)
    yield "outro-paper", dim + put("outro/newspaper") + write("outro/newspaper", "days", "23 Days") + write("outro/newspaper", "comment", BY_NAME["outro/newspaper"]["comments"][2]) + put("outro/button-menu-up", 222, 448) + put("outro/button-continue-over", 418, 448)


def screens():
    title = (put("title/background", 0, 0) + put("clouds/cloud-2", 100, 60, s=0.9) + put("clouds/cloud-1", 560, 46, s=0.7) + put("title/logo", 0, 0)
             + put("title/button-play-over", 320, 424) + put("title/button-erase-up", 564, 456))
    yield "title", title
    yield "ramp", ramp_scene()
    yield "flight-basic", flight(0, flyer(210, 220, 84, 2, 2), 440, hud=hud_basic() + put("hints/glide"))
    yield "flight-altimeter", flight(2, flyer(200, 200, 60, 3, 3), hud=hud_altimeter() + put("hints/rocket"))
    yield "flight-digital", flight(4, flyer(200, 220, 70, 4, 4), hud=hud_digital() + put("sky/wind-streaks", 0, 220, opacity=0.6))
    yield "splash", flight(0, put("effects/splash", 210, 402, frame=7), 400, hud=put("hints/tilt"))
    yield "shop", shop()
    yield "stage-5", stage(0, 5)
    yield "stage-50-locked", stage(4, 50, True)
    yield "stage-50", stage(4, 50)
    yield "results", results()
    yield "award", awards()
    yield "options", options()
    yield "options-confirm", options(True)
    yield "erase", erase()
    yield from story()


def build(png):
    global PNG
    PNG = png
    BY_NAME.update({a["name"]: a for a in lib.ART})
    lib.ART.clear()
    for name, body in screens():
        art(name, 640, 480, g(body, clip_path=clip(rect(0, 0, 640, 480, "#000"))))
    out, lib.ART[:] = lib.ART[:], []
    return out
