"""Synthesized sound effects for the Learn to Fly port.

`EFFECTS` maps each cue to (recipe, loudness of its strongest 100 ms in dB,
peak ceiling in dBFS).
"""

from synthkit import *

TAU = 2 * np.pi

# loopslide() seeks slide3 back to 0.65 s once it has played past 3.15 s.
SLIDE_FROM, SLIDE_TO = 0.65, 3.15


def noise(rng, dur, centre, width, t60=None, window=1024):
    """Band of noise; `centre` may be a function of time."""
    at = centre if callable(centre) else lambda t: centre
    x = shaped_noise(dur, lambda t, f: band(f, at(t), width), rng, window=window)
    return x * decay(x.size, t60) if t60 else x


def thump(f0, f1, dur, grit=0.0):
    return np.tanh((1 + grit) * sweep(f0, f1, dur, 9) * decay(samples(dur), dur))


def scatter(rng, dur, count, grain, late=2.0):
    """Debris: `grain(rng)` thrown at random times, thinning out towards the end."""
    parts = [(dur * rng.uniform() ** late, rng.uniform(0.25, 1), grain(rng)) for _ in range(count)]
    return mix(*parts, (dur, 0, np.zeros(1)))


def chunk(low, high, t60=0.09):
    """A tumbling lump of ice or packed snow."""
    def grain(rng):
        f = np.exp(rng.uniform(np.log(low), np.log(high)))
        n = samples(0.15)
        body = np.sin(TAU * f * seconds(n)) * decay(n, t60)
        return fade(body + 0.5 * butter(rng.normal(size=n), "bandpass", (f, f * 6), 1) * decay(n, t60 * 0.6), 0.0008, 0.02)
    return grain


def shard(low, high):
    """A ringing splinter."""
    def grain(rng):
        f = np.exp(rng.uniform(np.log(low), np.log(high)))
        n = samples(0.25)
        return fade(modes(f, n, [(1, 1, 0.2), (1.52, 0.6, 0.14), (2.31, 0.4, 0.08)]), 0.0005, 0.02)
    return grain


def droplet(rng):
    n = samples(0.07)
    f = rng.uniform(500, 1500)
    return np.sin(TAU * np.cumsum(f * (1 + 6 * seconds(n))) / SR) * decay(n, 0.05) * adsr(n, 0.003, 0.02)


def slide_bed():
    """2.5 s of belly on snow; periodic, so it can start and stop anywhere."""
    rng = rng_for("slide")
    dur = SLIDE_TO - SLIDE_FROM
    hiss = shaped_noise(dur, lambda t, f: band(f, 2100 * (1 + 0.15 * np.sin(TAU * t / dur)), 0.95) + 0.7 * band(f, 330, 0.7),
                        rng, loop=True)
    n = hiss.size
    t = seconds(n)
    crunch = np.zeros(n)
    for at in rng.uniform(0, n, 140).astype(int):
        bit = chunk(300, 1300, 0.04)(rng)
        np.add.at(crunch, (at + np.arange(bit.size)) % n, 0.16 * rng.uniform(0.2, 1) * bit)
    return hiss * (1 + 0.2 * np.sin(TAU * 6 * t / dur) + 0.12 * np.sin(TAU * 17 * t / dur + 1)) + crunch


def slide3(rng):
    """Push-off scrape, then the bed. Runs a little past 3.15 s to cover a late seek."""
    bed = slide_bed()
    n = samples(3.4)
    x = bed[(np.arange(n) - samples(SLIDE_FROM)) % bed.size]
    x = x * np.interp(seconds(n), (0, 0.08, 0.3, SLIDE_FROM), (0, 0.5, 0.75, 1))
    push = mix((0, 0.8, thump(180, 80, 0.15)), (0.02, 0.6, noise(rng, 0.35, lambda t: 900 + 3000 * t, 0.8) * adsr(samples(0.35), 0.05, 0.25)))
    x[:push.size] += push
    return x


def slide3_loop(rng):
    return slide_bed()


def jump(rng):
    """Boing off the ramp lip, a rush of air and a delighted squeak."""
    n = samples(0.55)
    t = seconds(n)
    spring = np.sin(TAU * np.cumsum((170 + 420 * t) * (1 + 0.16 * np.sin(TAU * 17 * t) * np.exp(-4 * t))) / SR) * decay(n, 0.5)
    air = noise(rng, 0.8, lambda t: 500 + 2600 * np.sin(np.pi * min(1, t / 0.8)), 0.6) * np.sin(np.pi * seconds(samples(0.8)) / 0.8) ** 1.5
    m = samples(0.22)
    f = np.interp(seconds(m), (0, 0.06, 0.22), (560, 880, 1050))
    squeak = harmonics(f, m, lambda k: k ** -0.6 * (band(k * f, 1900, 0.5) + 0.1), 14) * adsr(m, 0.02, 0.1)
    return room(mix((0, 1.0, np.tanh(1.5 * spring)), (0, 0.6, thump(160, 70, 0.14)), (0.02, 1.0, air), (0.2, 0.5, squeak / np.abs(squeak).max())), rng, 0.4, 0.2)


def jet(rng):
    """Rocket motor. Seamless loop."""
    dur = 2.0
    roar = shaped_noise(dur, lambda t, f: 1 / (1 + (f / 460) ** 1.6) + 0.14 * band(f, 2400, 0.9), rng, loop=True)
    t = seconds(roar.size)
    flutter = 1 + 0.2 * np.sin(TAU * 21 * t) + 0.12 * np.sin(TAU * 38.5 * t)
    return np.tanh(2.5 * (roar * flutter + 0.05 * np.sin(TAU * 58 * t)))


def Cash(rng):
    """Drawer clack, bell, coins."""
    clack = mix((0, 0.8, noise(rng, 0.03, 3000, 0.7, 0.02, 128)), (0.001, 0.8, thump(260, 150, 0.06)))
    bell = modes(2349, samples(0.8), [(1, 1, 0.8), (1.5, 0.6, 0.6), (2.76, 0.4, 0.3), (0.5, 0.2, 0.3)])
    coins = scatter(rng, 0.45, 12, shard(3200, 6500), 1.1)
    return mix((0, 0.7, clack), (0.05, 0.6, clack), (0.11, 0.7, bell), (0.18, 0.35, coins))


def splash(rng):
    """Belly-flop, spray and drips."""
    slap = mix((0, 1, thump(180, 55, 0.28)), (0, 1.6, noise(rng, 0.9, lambda t: 850 + 3000 * np.exp(-6 * t), 1.0, 0.6, 512)))
    spray = noise(rng, 1.3, 4000, 0.7) * np.interp(seconds(samples(1.3)), (0, 0.12, 0.4, 1.3), (0, 1, 0.45, 0))
    return mix((0, 1, slap), (0.03, 0.55, spray), (0.3, 0.22, scatter(rng, 1.0, 28, droplet, 1.3)))


def skip(rng):
    """Skimming off the surface: a short wet smack with a bounce in it."""
    n = samples(0.2)
    bounce = np.sin(TAU * np.cumsum(230 + 1500 * seconds(n)) / SR) * decay(n, 0.18)
    return mix((0, 0.8, thump(230, 90, 0.1)), (0, 1.5, noise(rng, 0.4, lambda t: 1500 + 2500 * np.exp(-9 * t), 0.9, 0.25, 512)),
               (0.03, 0.6, bounce), (0.1, 0.2, scatter(rng, 0.35, 9, droplet, 1.2)))


def button_over(rng):
    n = samples(0.06)
    return modes(1046, n, [(1, 1, 0.06), (2, 0.2, 0.04)]) * adsr(n, 0.002, 0.02)


def button(rng):
    return mix((0, 0.8, marimba(79, 0.1)[:samples(0.09)] * adsr(samples(0.09), 0.001, 0.04)), (0.055, 1, marimba(84, 0.2)))


def achievement(rng):
    """Four rising bells over a brass chord."""
    parts = [(0.09 * i, 0.5, glockenspiel(note, 0.5)) for i, note in enumerate((79, 84, 88, 91))]
    parts += [(0.27, 0.28, brass(note, 0.7)) for note in (60, 64, 67, 72)]
    return room(mix(*parts), rng, 1.0, 0.3)


def iceberg_crash(rng):
    """Outro iceberg shattering under one determined penguin."""
    roar = shaped_noise(2.6, lambda t, f: 1 / (1 + (f / (170 + 4800 * np.exp(-3.5 * t))) ** 2), rng) * decay(samples(2.6), 2.4)
    return room(mix((0, 1.3, noise(rng, 0.25, 2800, 1.1, 0.12, 256)), (0, 1.2, thump(190, 42, 1.1, 1)), (0, 2.2, roar),
                    (0.05, 0.35, scatter(rng, 1.4, 60, shard(1300, 5200))), (0.1, 0.7, scatter(rng, 1.9, 50, chunk(110, 800, 0.14), 1.4))), rng, 1.3, 0.3)


CEILING = -3.0
EFFECTS = {
    "slide3": (slide3, -17, CEILING), "slide3_loop": (slide3_loop, -17, CEILING), "jump": (jump, -9, CEILING),
    "jet": (jet, -15, CEILING), "Cash": (Cash, -14, CEILING), "splash": (splash, -11, CEILING), "skip": (skip, -13, CEILING),
    "button": (button, -17, CEILING), "button_over": (button_over, -21, CEILING),
    "achievement": (achievement, -14, CEILING), "iceberg_crash": (iceberg_crash, -10, CEILING),
}
LOOPS = {"slide3_loop", "jet"}


def effect(name):
    recipe, loud, ceiling = EFFECTS[name]
    return level_effect(recipe(rng_for(name)), loud, ceiling, loop=name in LOOPS)
