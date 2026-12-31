"""Original music for the Learn to Fly port."""

from synthkit import *

# The first game plays its music at full volume, so it is mastered quieter than
# the sequel's, whose scripts turn it down.
SHOP_LUFS = -19.5
FLIGHT_LUFS = -20.0


def shop():
    """Title and shop: ukulele, marimba and brushes with nowhere to be. In F."""
    chords = """Fmaj7 | Dm7 | Gm7 | C7 | Fmaj7 | Dm7 | Bbmaj7 | C7 | Bbmaj7 | Am7 | Gm7 | Fmaj7 | Bbmaj7 | Bdim7 | C7 | C7
        | Fmaj7 | Dm7 | Gm7 | C7 | Bbmaj7 | C7 | Fmaj7 | C7"""
    s = Song("shop", 96, chords, swing=0.12, room=1.5)
    tune = """a5*3 c6 a5*2 f5*2 | -*2 f5 a5 c6*4 | bb5*3 a5 g5*2 d5*2 | e5*2 g5*4 -*2
        | a5*3 c6 f6*2 c6*2 | -*2 d6 c6 a5*4 | bb5*2 a5 bb5 d6*2 f5*2 | g5*6 -*2
        | d6*3 bb5 f5*2 bb5*2 | c6*3 a5 e5*2 a5*2 | bb5*2 g5 bb5 d6*2 bb5*2 | a5*2 c6 a5 f5*4
        | d5 f5 bb5 d6 f6*2 d6*2 | ab5 b5 d6 f6 d6*2 b5*2 | c6*3 bb5 g5*2 e5*2 | c5*2 e5 g5 bb5*2 -*2
        | a5*3 c6 a5*2 f5*2 | -*2 f5 a5 d6*2 c6*2 | bb5*3 d6 bb5*2 g5*2 | e6*2 d6 c6 bb5*2 g5*2
        | f5 bb5 d6*2 c6 bb5 f5*2 | g5*2 bb5 c6 e6*2 c6*2 | f6*2 c6*2 a5*2 f5*2 | -*8"""
    s.tune(marimba, tune, 0, 0.2, 0.3, transpose=-12)
    s.tune(whistle, tune, -5, -0.05, 0.4)
    s.comp(ukulele, "x..x..x.x..x..x.", 60, -7, -0.4, strum=0.018)
    s.comp(epiano, "x...............", 57, -13, 0.35, 0.35)
    s.arp(glockenspiel, (3, None, None, 2, None, None, 1, None), 77, -17, 0.5, steps=8, bars=range(8, 16))
    s.bass(upright, "R - - 5 R - 5 b", 29, -4)
    s.drum(brush, "....x..o....x..o", -13, -0.2)
    s.drum(shaker, "x.o.x.o.x.o.x.o.", -18, 0.4)
    s.drum(woodblock, "..............x.|......x.........", -17, 0.45)
    s.drum(kick, "x.......x.......", -8)
    return s.mixdown(SHOP_LUFS)


def beat():
    """Flight: an oom-pah belly-flop gallop in G that grows as it goes round."""
    chords = """G | G | C | D7 | G | Em | Am D7 | G | C | G/B | A7 | D | C | G/B | Am | D7
        | G | G | C | D7 | G | Em | Am D7 | G | Em | Em | C | G | Em | A7 | C | D7"""
    s = Song("beat", 140, chords, room=1.2)
    first = """d5 g5 - g5 a5 b5*2 g5 | b5*2 a5 g5 e5*2 d5*2 | e5 g5 - g5 a5 g5*2 e5 | f#5*2 a5 c6*2 a5 f#5 d5
        | d5 g5 - g5 a5 b5*2 d6 | e6*2 d6 b5 g5*2 - g5 | a5 b5 c6 a5 f#5 e5 d5 f#5 | g5*3 - g4 - g5*2"""
    second = """g5*3 e5 c5*2 e5 g5 | b5*3 g5 d5*2 g5*2 | a5 a5 - c#6 e6*2 c#6 a5 | d6*3 a5 f#5*2 - d5
        | e6 - e6 d6 c6*2 g5*2 | d6 - d6 c6 b5*2 g5*2 | c6 b5 a5 b5 c6 d6 e6 c6 | d6*2 - d6 - d6 e6 f#6"""
    third = """e5*2 g5 b5 e6*3 b5 | d6 b5 g5 b5 e5*4 | e5*2 g5 c6 e6*3 c6 | d6 b5 g5 b5 d5*4
        | e5 g5 b5 e6 g6*2 e6*2 | c#6 e6 a5 c#6 e6*4 | c6 e6 g6 e6 c6 g5 e5 g5 | f#5 a5 c6 d6 f#6 d6 a5*2"""
    whole = "|".join((first, second, first, third))
    s.tune(whistle, whole, 0, 0.1, 0.25)
    s.tune(xylophone, second, -7, 0.4, 0.25, start=8)
    s.tune(brass, "|".join((first, third)), -3, -0.15, 0.25, start=16, transpose=-12)
    s.tune(brass, "|".join((first, third)), -8, 0.35, 0.25, start=16, transpose=-12, harmony=3)
    s.tune(kazoo, second, -9, -0.4, 0.2, start=8, harmony=3)
    s.comp(ukulele, "..x...x...x.x.x.", 60, -8, -0.4, strum=0.018)
    s.comp(accordion, "....x.......x...", 57, -11, 0.4, hold=0.35)
    s.arp(banjo, (0, 2, 1, 3, 2, 1, 3, 2), 60, -13, -0.6, bars=range(16, 32))
    s.bass(tuba, "R - 5 - R - 5 b", 31, -4)
    s.drum(kick, "X.......X.......", -6, bars=range(16))
    s.drum(kick, "X...X...X...X...", -6, bars=range(16, 32))
    s.drum(snare, "....x.......x..o", -9, bars=range(16))
    s.drum(snare, "o.oxX.ooo.oxX.oo", -8, bars=range(16, 31))
    s.drum(snare, "x.x.x.xxxxxxXXXX", -8, bars=(31,))
    s.drum(hat, "x.x.x.x.x.x.x.x.", -17, 0.3)
    s.drum(woodblock, "x..x..x...x.x...", -16, 0.45)
    s.drum(tambourine, "....x.......x...", -17, -0.5, bars=range(16, 32))
    s.drum(crash, "X" + "." * 15, -12, 0.3, bars=(0, 16, 24))
    return s.mixdown(FLIGHT_LUFS, 1.25)


def intro():
    """Opening cartoon, 1331 frames: a penguin reads he cannot fly, sulks, then schemes."""
    chords = """F | Dm | Gm | C7 | F | A7 | Bb | Bdim7 | Dm | Bb | Gm | A7 | Dm | Bb | C | C7 | F | Bb C7 | F"""
    s = Song("intro", 108, chords, swing=0.06, loop=False, tail=2.1, room=1.6)
    stroll = """c5 f5 a5*2 g5 f5 c5*2 | d5 f5 a5*2 g5*2 f5*2 | bb4 d5 g5*2 f5 d5 bb4*2 | c5*2 e5*2 g5*2 bb5*2
        | a5*2 f5 a5 c6*2 a5*2 | c#6*2 a5 g5 e5*4 | d6*2 bb5 f5 d5*2 f5*2 | d5 f5 ab5 b5 d6*4"""
    sulk = """a4*3 d5 f5*4 | d5*3 bb4 f4*4 | g4*3 bb4 d5*2 g5*2 | e5*2 c#5*2 a4*4"""
    scheme = """d5 - f5 - a5 - f5 a5 | bb5 - f5 - d5 f5 bb5*2 | c6 - g5 - e5 g5 c6*2 | bb5 c6 d6 e6 g6*2 e6*2
        | f6*2 c6 f6 a5*2 c6*2 | d6 f6 bb5 d6 c6 e6 g6 e6 | f6*2 c6*2 f5*4"""
    s.tune(clarinet, stroll, 0, 0.1, 0.3)
    s.tune(pizzicato, stroll, -8, -0.3, 0.3)
    s.tune(clarinet, sulk, 0, 0.0, 0.45, start=8)
    s.tune(pizzicato, scheme, 0, -0.2, 0.3, start=12)
    s.tune(whistle, scheme, -4, 0.15, 0.35, start=12)
    s.tune(brass, "|".join(scheme.split("|")[4:]), -1, -0.1, 0.3, start=16, transpose=-12)
    s.comp(ukulele, "..x...x...x...x.", 60, -9, -0.4, strum=0.02, bars=range(8))
    s.comp(strings, "X...............", 57, -8, 0.0, 0.45, hold=1.0, spread=0.6, bars=range(8, 12))
    s.comp(marimba, "..x...x...x...x.", 58, -9, 0.4, 0.25, bars=range(12, 16))
    s.comp(ukulele, "..x.x.x...x.x.x.", 60, -8, -0.4, strum=0.02, bars=(16, 17))
    s.comp(ukulele, "X...X...X.......", 60, -8, -0.4, strum=0.03, bars=(18,))
    s.bass(tuba, "R - 5 - R - 5 b", 29, -4, bars=[*range(8), *range(12, 18)])
    s.bass(upright, "R - - - 5 - - b", 29, -5, bars=range(8, 12))
    s.bass(tuba, "R - 5 - R - - -", 29, -4, bars=(18,))
    s.drum(brush, "....x.......x...", -13, -0.2, bars=range(8))
    s.drum(woodblock, "x.....x...x.....", -15, 0.4, bars=[*range(8), *range(12, 18)])
    s.drum(snare, "o.o.o.o.x.x.x.xx", -12, 0.1, bars=(14, 15))
    s.drum(kick, "X...X...X...X...", -6, bars=(16, 17))
    s.drum(snare, "....X.......X.xx", -8, 0.1, bars=(16, 17))
    s.drum(crash, "X.......X.......", -11, 0.3, bars=(18,))
    s.drum(crash, "X" + "." * 15, -13, 0.3, bars=(16,))
    return s.mixdown(SHOP_LUFS)


def outro():
    """Ending: eight bars of rising dread, then the iceberg goes and everyone cheers.

    The tempo puts bar 9 on frame 439 (265 + 113 + 61), where the outro's
    iceberg starts to shatter; the last chord rings out near frame 1179.
    """
    chords = """Dm | Dm | Bb | C | Dm | Gm | A7 | A7 | D | G | D/F# | A7 | Bm | G | Em A7 | D
        | G | D/F# | Em A7 | D"""
    s = Song("outro", 8 * 4 * 60 / (439 / 30), chords, loop=False, tail=2.7, room=2.0)
    climb = """d5*4 f5*2 a5*2 | d6*3 c6 a5*4 | bb5*4 d6*2 f6*2 | e6*3 c6 g5*4 | d6*2 a5 d6 f6*2 d6*2
        | g6*2 f6 d6 bb5*2 g5*2 | a5*2 c#6*2 e6*2 g6*2 | a5 c#6 e6 g6 a5 c#6 e6 a6"""
    cheer = """d6*2 a5 d6 f#6*3 e6 | d6*2 b5 d6 g6*2 b5*2 | a5 d6 f#6 a6 f#6*2 d6*2 | e6*3 c#6 a5*2 c#6*2
        | d6*2 b5 d6 f#6*3 d6 | g6 f#6 e6 d6 b5*2 d6*2 | e6*2 g6*2 e6*2 c#6*2 | d6*3 a5 d6*4
        | b5 d6 g6*2 d6*2 b5*2 | a5 d6 f#6*2 d6*2 a5*2 | g5 b5 e6 g6 e6 c#6 a5 c#6 | d6*2 a5*2 d6*4"""
    s.tune(strings, climb, 0, 0.0, 0.45, legato=1.0)
    s.tune(brass, climb, -4, -0.2, 0.4, transpose=-12)
    s.tune(brass, cheer, 0, -0.15, 0.35, start=8, transpose=-12)
    s.tune(brass, cheer, -7, 0.3, 0.35, start=8, transpose=-12, harmony=3)
    s.tune(whistle, cheer, -3, 0.15, 0.35, start=8)
    s.arp(pizzicato, (0, 1, 2, 1), 57, -7, 0.35, steps=16, bars=range(8))
    s.comp(strings, "X.......X.......", 57, -11, 0.0, 0.4, spread=0.6)
    s.comp(ukulele, "..x.x.x...x.x.x.", 60, -9, -0.45, strum=0.018, bars=range(8, 19))
    s.bass(electric_bass, "R R R R R R R R", 28, -4, bars=range(8))
    s.bass(tuba, "R - 5 - R - 5 b", 28, -4, bars=range(8, 19))
    s.bass(tuba, "R - 5 - R - - -", 28, -4, bars=(19,))
    s.drum(low_tom, "X..x..x.X..x..x.", -9, -0.3, bars=range(8))
    s.drum(snare, "x.x.x.x.xxxxXXXX", -8, 0.1, 0.2, bars=(7,))
    s.drum(kick, "X...X...X...X...", -6, bars=range(8, 19))
    s.drum(snare, "o.oxX.ooo.oxX.oo", -8, 0.05, bars=range(8, 19))
    s.drum(tambourine, "x.x.x.x.x.x.x.x.", -17, 0.4, bars=range(8, 19))
    s.drum(crash, "X" + "." * 15, -9, 0.3, bars=(8, 12, 16))
    s.drum(crash, "X.......X.......", -9, -0.3, bars=(19,))
    return s.mixdown(SHOP_LUFS, 1.3)


TRACKS = {f.__name__: f for f in (shop, beat, intro, outro)}


def track(name):
    return TRACKS[name]()
