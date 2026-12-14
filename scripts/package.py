"""Package a native build, then run the extracted app outside the checkout."""
import argparse
from pathlib import Path
import tarfile
import tempfile
import zipfile

from capture import APP, ROOT, SMOKE, capture


def package(binary, archive):
    if binary.name != APP or not binary.is_file():
        raise ValueError(f"Expected a native {APP} binary")
    files = {APP: binary, "README.md": ROOT / "README.md"}
    for pattern in ("data/*.json", "data/scenarios/*.json", "docs/*.md", "assets/*.svg", "assets/screenshots/*.png"):
        for path in sorted(ROOT.glob(pattern)):
            files[path.relative_to(ROOT).as_posix()] = path

    archive.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as work:
        if archive.name.endswith(".zip"):
            with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as out:
                for name, path in files.items():
                    out.write(path, f"Miyawaki/{name}")
            with zipfile.ZipFile(archive) as bundle:
                bundle.extractall(work)
        elif archive.name.endswith(".tar.gz"):
            with tarfile.open(archive, "w:gz") as out:
                for name, path in files.items():
                    out.add(path, f"Miyawaki/{name}")
            with tarfile.open(archive) as bundle:
                bundle.extractall(work, filter="data")
        else:
            raise ValueError("Use .zip or .tar.gz")
        extracted = Path(work) / "Miyawaki"
        for name in (APP, "data/plants.json", "data/templates.json", "data/reserva-central.json",
                     "data/scenarios/native.json", "data/establishment.json", "docs/establishment.md",
                     "docs/guide.md", "assets/screenshots/park.png"):
            if not (extracted / name).is_file():
                raise FileNotFoundError(name)
        capture(extracted / APP, ROOT / "target/package-smoke", SMOKE)
    print(f"Verified {archive}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    package(args.binary, args.archive)
