# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.6.0", "scipy==1.18.1", "soundfile==0.14.0"]
# ///
"""Builds every sound in `rust-port/assets/audio/` plus its index, `cues.json`.

    uv run tools/audio/make_audio.py                 # everything, a few seconds
    uv run tools/audio/make_audio.py beat Cash       # just these, index untouched

Everything is synthesized from the code in this folder; there are no samples.
Follow up with `check_audio.py`.
"""

import json
import os
import re
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.dont_write_bytecode = True

import numpy as np
import soundfile as sf

import effects
import music
import oggfile
from synthkit import SR, loudness, punch

PORT = Path(__file__).resolve().parents[2]
SCRIPTS = PORT.parent / "scripts"
OUT = PORT / "assets" / "audio"
SHOP_SCREENS = "Title screen (frame 62), shop screen (main timeline frame 8); one loop, restarted on each"

# cue: (kind, loops, volume, when it plays, extra fields)
CUES = {
    "shop": ("music", True, 1, SHOP_SCREENS, {}),
    "beat": ("music", True, 1, "Flight: starts from the top the moment the penguin leaves the ramp, silent during the slide", {}),
    "slide3": ("sfx", False, 0.4, "Ramp slide, from the first frame until takeoff", {
        "volume_rule": "min(speed / 2 + 40, 100) / 100, every tick",
        "loop_from_seconds": 0.65, "loop_to_seconds": 3.15,
        "loop_rule": "The original seeks from loop_to back to loop_from. Bevy's Vorbis decoder cannot seek, so swap to "
                     "slide3_loop at loop_to instead; its first sample continues this file."}),
    "jump": ("sfx", False, 0.65, "Takeoff", {"volume_rule": "min(speed / 2 - 15, 65) / 100, at least 0"}),
    "jet": ("sfx", True, 0.55, "Rocket burning; stops when the key is released, fuel runs out or the penguin lands",
            {"volume_rule": "(40 + lvlro * 15) / 100, so 0.55 to 1.0"}),
    "Cash": ("sfx", False, 1, "Shop purchase", {}),
}
# Sounds the scripts never name, for moments that would otherwise be silent.
EXTRAS = {
    "slide3_loop": ("sfx", True, 0.4, "slide3 from 0.65 s to 3.15 s as a ready-made loop, same volume rule", {}),
    "splash": ("sfx", False, 0.9, "Suggested: landing in the sea, with the splash animation (Main timeline.as:537)", {}),
    "skip": ("sfx", False, 0.8, "Suggested: bouncing off the sea (Main timeline.as:526)", {}),
    "button": ("sfx", False, 1, "Suggested: button released", {}),
    "button_over": ("sfx", False, 1, "Suggested: pointer enters a button", {}),
    "achievement": ("sfx", False, 1, "Suggested: achievements screen after the results", {}),
    "iceberg_crash": ("sfx", False, 1, "Suggested: outro frame 439, outro3anim frame 61", {}),
    "intro": ("music", False, 1, "Suggested: intro cartoon, 1331 frames, from frame 1", {}),
    "outro": ("music", False, 1, "Suggested: outro from frame 1; bar 9 lands on the iceberg at frame 439", {}),
}


def script_lines():
    """Every live line that names a sound: {cue: {script: [line numbers]}}."""
    found = {}
    call = re.compile(r'(?:playSfx|playBgm|loadBgm|attachSound)\("([^"]+)"')
    for path in sorted(SCRIPTS.rglob("*.as")):
        text = path.read_text(encoding="utf-8", errors="replace")
        for number, line in enumerate(text.splitlines(), 1):
            for name in call.findall(line.split("//")[0]):
                where = found.setdefault(name.removesuffix(".wav"), {})
                where.setdefault(path.relative_to(PORT.parent).as_posix(), []).append(number)
    return found


def index():
    """cues.json entries, without the measurements."""
    lines = script_lines()
    entries = []
    for table, extra in ((CUES, False), (EXTRAS, True)):
        for cue, (kind, loop, volume, when, more) in table.items():
            entry = {"cue": cue, "file": f"{cue}.ogg", "kind": kind, "loop": loop, "volume": volume, "when": when,
                     "scripts": lines.get(cue, {})} | more
            entries.append(entry | {"extra": True} if extra else entry)
    return entries


def build(cue):
    audio = effects.effect(cue) if cue in effects.EFFECTS else music.track(cue)
    path = OUT / f"{cue}.ogg"
    oggfile.write(path, audio, SR, 0.45)
    decoded, _ = sf.read(path)
    measured = {
        "seconds": round(len(decoded) / SR, 3), "samples": len(decoded), "channels": audio.ndim,
        "peak_dbfs": round(float(20 * np.log10(np.abs(decoded).max())), 1),
    }
    if audio.ndim == 2:
        measured["lufs"] = round(float(loudness(decoded)), 1)
    else:
        measured["punch_db"] = round(float(punch(decoded)), 1)
    return measured


def main():
    wanted = sys.argv[1:]
    entries = index()
    cues = [e["cue"] for e in entries]
    unknown = set(wanted) - set(cues)
    if unknown:
        sys.exit(f"unknown cues: {', '.join(sorted(unknown))}")
    OUT.mkdir(parents=True, exist_ok=True)
    chosen = wanted or cues
    with ProcessPoolExecutor(max(1, (os.cpu_count() or 2) - 2)) as pool:
        measured = dict(zip(chosen, pool.map(build, chosen)))
    if wanted:
        for cue in chosen:
            print(cue, measured[cue])
        return
    document = {
        "about": "Original synthesized audio, no samples or third-party material. Built by tools/audio/make_audio.py; edit that, not this.",
        "volume": "Linear gain, from the original scripts. The options menu only switches the master between 100 and 0.",
        "cues": [e | measured[e["cue"]] for e in entries],
    }
    (OUT / "cues.json").write_text(json.dumps(document, indent=1, ensure_ascii=False) + "\n")
    size = sum(f.stat().st_size for f in OUT.glob("*.ogg"))
    print(f"{len(cues)} cues, {size / 1e6:.2f} MB")


if __name__ == "__main__":
    main()
