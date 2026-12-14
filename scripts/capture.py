"""Capture the native app for CI or regenerate the documentation gallery."""
import argparse
import hashlib
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
APP = "miyawaki.exe" if os.name == "nt" else "miyawaki"
GALLERY = {
    # File stem, view, season and whether to hide the editor.
    "park": ("6", "Spring", False),
    **{s: (s, "Spring", False) for s in (
        "gallery", "new", "placing", "inspect", "paths", "plan", "help", "lagoon", "pocket",
        "water", "soil", "method", "costs", "evidence", "neighbors"
    )},
    "arrayanes": ("arrayanes", "Autumn", False),
    "arrayanes-walk": ("walk:arrayanes", "Autumn", False),
    "waterfront": ("walk:lagoon", "Spring", False),
    "lakeshore": ("walk:arrayanes", "Autumn", False),
    "plaza": ("plaza", "Autumn", False),
    "care": ("care", "Spring", False),
    "dimensions": ("dimensions", "Spring", False),
    "people": ("people", "Spring", False),
    "swap": ("swap", "Spring", False),
    "walk": ("walk", "Spring", False),
    "compare": ("compare", "Spring", False),
    "study": ("study", "Spring", False),
    "flowers": ("flowers", "Summer", False),
    "espino": ("spines", "Spring", False),
    "quillay": ("plant:quillay", "Winter", False),
    "arrayan": ("plant:arrayan", "Autumn", False),
    "framework": ("plant:quillay", "Spring", False),
    "seedling": ("plant:quillay", "Spring", False),
    "palm": ("plant:palma-chilena", "Spring", False),
    "araucaria": ("plant:araucaria", "Summer", False),
    "notro": ("plant:notro", "Autumn", False),
    "espino-pods": ("plant:espino", "Summer", False),
    "chilco": ("plant:chilco", "Autumn", False),
    "coiron": ("plant:coiron", "Summer", False),
    "blue": ("plant:azul-de-cordillera", "Spring", False),
    "nalca": ("plant:nalca", "Summer", False),
    "litre": ("plant:litre", "Summer", False),
    "algarrobo": ("plant:algarrobo", "Summer", False),
    "orchid": ("plant:orquidea", "Spring", False),
    "boldo": ("plant:boldo", "Winter", False),
    "patagua": ("plant:patagua", "Spring", False),
    "site": ("site", "Spring", False),
    "dense": ("dense", "Spring", False),
    "grove": ("grove", "Spring", False),
    "winter-walk": ("walk", "Winter", True),
    **{s.lower(): ("10", s, True) for s in ("Spring", "Summer", "Autumn", "Winter")},
}
SMOKE = ("park", "winter-walk", "arrayanes-walk", "arrayan", "site", "care", "dimensions", "people",
         "gallery", "water", "method", "new", "swap", "plan", "paths", "help", "neighbors", "waterfront")
PREVIEWS = ("native", "people", "lagoon", "plaza", "pocket", "reserve", "arrayanes")


def capture(binary, output, views, *, thumbnails=False):
    binary = binary.resolve(strict=True)
    output.mkdir(parents=True, exist_ok=True)
    seen = set()
    for name in views:
        env = os.environ.copy()
        for flag in ("CLEAN", "THUMB", "WOOD", "FIXED", "YEAR", "GRAPHICS", "PROFILE", "SYNC_GL",
                     "YAW", "WATER_TIME"):
            env.pop("MIYAWAKI_" + flag, None)
        if thumbnails:
            view, season, clean = name, "Autumn" if name in ("plaza", "arrayanes") else "Spring", True
            env["MIYAWAKI_THUMB"] = "1"
        else:
            view, season, clean = GALLERY[name]
        if name == "lakeshore":
            env["MIYAWAKI_YAW"] = "-1.42"
        elif name in ("framework", "seedling"):
            env.update(MIYAWAKI_WOOD="1", MIYAWAKI_FIXED="1",
                       MIYAWAKI_YEAR="3" if name == "seedling" else "10")
        elif name == "palm":
            env["MIYAWAKI_YEAR"] = "4"
        elif name == "notro":
            env["MIYAWAKI_YEAR"] = "12"
        if clean:
            env["MIYAWAKI_CLEAN"] = "1"
        with tempfile.TemporaryDirectory() as work:
            png = Path(work).resolve() / "capture.png"
            env.update(MIYAWAKI_CAPTURE=str(png), MIYAWAKI_VIEW=view, MIYAWAKI_SEASON=season)
            cmd = [str(binary)]
            if sys.platform == "linux" and not (env.get("DISPLAY") or env.get("WAYLAND_DISPLAY")):
                cmd = ["xvfb-run", "-a", "-s", "-screen 0 1600x1000x24", *cmd]
            # Debug and release builds exercise embedded data. Extracted
            # packages read editable JSON next to the executable.
            subprocess.run(cmd, check=True, env=env, cwd=work, timeout=90)
            data = png.read_bytes()
        if not data.startswith(b"\x89PNG\r\n\x1a\n") or not data.endswith(b"IEND\xaeB\x60\x82"):
            raise ValueError(f"{name} produced an incomplete PNG")
        w, h = struct.unpack(">II", data[16:24])
        digest = hashlib.sha256(data).digest()
        small = (w, h) != (480, 360) if thumbnails else min(w, h) < 480
        if small or len(data) < 16_384 or digest in seen:
            raise ValueError(f"{name} produced a small, blank or duplicate frame")
        seen.add(digest)
        (output / f"{name}.png").write_bytes(data)
        print(f"Captured {name} ({w} x {h})", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--gallery", action="store_true", help="Refresh assets/screenshots")
    mode.add_argument("--previews", action="store_true", help="Refresh embedded scenario cards")
    parser.add_argument("--binary", type=Path)
    args = parser.parse_args()
    profile = "release" if args.gallery or args.previews else "debug"
    capture(
        args.binary or ROOT / "target" / profile / APP,
        ROOT / ("assets/scenarios" if args.previews else "assets/screenshots" if args.gallery else "target/smoke"),
        PREVIEWS if args.previews else GALLERY if args.gallery else SMOKE,
        thumbnails=args.previews,
    )
