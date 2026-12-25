#!/usr/bin/env python3
"""Cuts Mechvibes (CC BY 4.0) sound sprites into Clackski's one-file-per-sound layout.

Usage: import-mechvibes.py DIR, where DIR/<pack>/ holds config.json and audio.ogg.
Needs ffmpeg.
"""
import json
import pathlib
import subprocess
import sys

# Mechvibes pack -> Clackski switch id
PACKS = {
    "cherrymx-black-abs": "mxblack-abs",
    "cherrymx-black-pbt": "mxblack-pbt",
    "cherrymx-blue-abs": "mxblue-abs",
    "cherrymx-blue-pbt": "mxblue-pbt",
    "cherrymx-brown-abs": "mxbrown-abs",
    "cherrymx-brown-pbt": "mxbrown-pbt",
    "cherrymx-red-abs": "mxred",
    "eg-crystal-purple": "crystalpurple",
    "eg-oreo": "oreo",
    "topre-purple-hybrid-pbt": "toprepurple",
}
# Clackski sound -> the recorded key it is taken from
PRESS = {
    "GENERIC_R0": "Digit4",
    "GENERIC_R1": "KeyE",
    "GENERIC_R2": "KeyF",
    "GENERIC_R3": "KeyV",
    "GENERIC_R4": "AltLeft",
    "SPACE": "Space",
    "ENTER": "Enter",
    "BACKSPACE": "Backspace",
}
RELEASE = {"GENERIC": "KeyF", "SPACE": "Space", "ENTER": "Enter", "BACKSPACE": "Backspace"}


def cut(source, start_ms, end_ms, target):
    length = (end_ms - start_ms) / 1000
    subprocess.run(
        ["ffmpeg", "-loglevel", "error", "-y", "-i", str(source),
         "-af", f"atrim=start={start_ms / 1000}:duration={length},asetpts=PTS-STARTPTS,"
                f"afade=t=out:st={max(length - 0.004, 0)}:d=0.004",
         "-ac", "1", "-c:a", "pcm_s16le", str(target)],
        check=True,
    )


def main():
    source_dir = pathlib.Path(sys.argv[1])
    out_dir = pathlib.Path(__file__).resolve().parent.parent / "assets" / "sounds"
    for pack, switch in PACKS.items():
        config = json.loads((source_dir / pack / "config.json").read_text())
        keys = config["definitions"]
        for part, sounds, index in (("press", PRESS, 0), ("release", RELEASE, 1)):
            folder = out_dir / switch / part
            folder.mkdir(parents=True, exist_ok=True)
            for name, key in sounds.items():
                timing = keys[key]["timing"]
                if index < len(timing):
                    cut(source_dir / pack / "audio.ogg", *timing[index], folder / f"{name}.wav")
        print(switch)


if __name__ == "__main__":
    main()
