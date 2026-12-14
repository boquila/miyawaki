"""Export one review row per field. Optionally compare the pinned Rasgos-CL table."""
import argparse
from collections import Counter
import csv
import hashlib
import io
import json
from pathlib import Path
import zipfile

ROOT = Path(__file__).resolve().parents[1]
RASGOS = {
    "rasgos_max_height_m": "Max_plant_height",
    "rasgos_leaf": "Leaf_organization_1",
    "rasgos_leaf_habit": "Leaf_habit",
    "rasgos_fruit": "Fruit_type_2",
    "rasgos_pollination": "Pollination_syndrome_2",
}
# Alfaro et al. (2023), doi:10.1111/geb.13755, CC BY 2.0. See docs/plants.md.
TABLE = "https://raw.githubusercontent.com/dylancraven/Rasgos-CL/a097417af7098b6a7568a4114d398e255687e772/Data/RasgosCL_aggregatedspp.csv"
SHA256 = "9f4599cca1f91166aeed470dad4182dfa605604310c8cf84e63450226246351e"


def unique(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ValueError(f"duplicate key {key!r}")
        obj[key] = value
    return obj


def read(path):
    try:
        return json.loads(path.read_text(encoding="utf-8-sig"), object_pairs_hook=unique)
    except ValueError as error:
        raise ValueError(f"{path}: {error}") from error


def reference(path):
    if hashlib.sha256(path.read_bytes()).hexdigest() != SHA256:
        raise ValueError(f"Expected the exact CSV from {TABLE}")
    rows = {}
    with path.open(encoding="utf-8-sig", newline="") as file:
        for record in csv.DictReader(file):
            if record["traitName"] in RASGOS.values():
                key = record["accepted_species"], record["traitName"]
                if key in rows:
                    raise ValueError(f"ambiguous aggregate {key}")
                rows[key] = record
    return rows


def fields(obj, prefix="", inherited=None, evidence=None):
    """Expand annual arrays and observations. Retain RGB triplets and seasons as units."""
    claim = evidence.get(prefix, inherited)
    if isinstance(obj, dict):
        for k, v in obj.items():
            path = f"{prefix}.{k}" if prefix else k
            if path not in {"id", "order", "growth_source", "water_response.source"}:
                yield from fields(v, path, claim, evidence)
    elif prefix in {"height_m", "spread_m", "observations", "water_response.dry"}:
        for index, value in enumerate(obj):
            yield from fields(value, f"{prefix}[{index}]", claim, evidence)
    elif obj is not None:
        yield prefix, obj, claim or {}


def audit(directory, table):
    plant = read(directory / "traits.json")
    growth = read(directory / "growth.json")
    sources = read(directory / "sources.json")
    evidence = unique((field, row) for row in sources["evidence"] for field in row["fields"])
    if plant["id"] != directory.name or plant.keys() & growth.keys():
        raise ValueError(f"{directory}: check ID and duplicated fields")
    name = plant["scientific"]
    if table is not None:
        for field, trait in RASGOS.items():
            row = table.get((name, trait))
            expected = row["traitValue"] if row else None
            if field == "rasgos_max_height_m" and row:
                if row["traitUnit"] != "m":
                    raise ValueError(f"{name}: unexpected height unit")
                expected = float(expected)
            if expected != plant.get(field):
                raise ValueError(f"{name} {field}: catalog {plant.get(field)!r}, table {expected!r}")
    for path, value, claim in fields(plant | growth, evidence=evidence):
        row = (table or {}).get((name, RASGOS.get(path)), {})
        agreement = row.get("agreement", "")
        flag = "" if claim else "No field evidence"
        if agreement not in ("", "NA") and float(agreement) < 0.8:
            flag = "Low agreement"
        yield {
            "id": directory.name, "name": plant["name"], "scientific": name, "group": plant["group"],
            "field": path, "value": json.dumps(value, ensure_ascii=False) if isinstance(value, list) else value,
            "basis": claim.get("basis", "unreviewed"),
            "citation": sources["references"][claim["source"]] if "source" in claim else "",
            "notes": claim.get("notes", ""), "reviewer": claim.get("reviewer", ""),
            "Rasgos_trait": RASGOS.get(path, ""), "obs": row.get("obs", ""),
            "agreement": agreement, "review_flag": flag,
        }


def observations(rows):
    """Keep empirical measurements and site comparisons separate from model inputs."""
    index = {(r["id"], r["field"]): r for r in rows}
    for r in rows:
        path = r["field"]
        if not (path.startswith("observations[") and path.endswith(".height_m")):
            continue
        prefix = path.removesuffix("height_m")
        def lookup(field):
            return index.get((r["id"], prefix + field), {})

        year = lookup("year")["value"]
        height = index.get((r["id"], f"height_m[{year}]"), {}).get("value")
        survival = lookup("survival_pct")
        collar = lookup("collar_mm")
        yield {
            "id": r["id"], "name": r["name"], "year": year,
            "comparison_only": lookup("comparison_only").get("value", False),
            "field_m": r["value"], "design_m": height,
            "design_minus_field_m": round(height - r["value"], 5) if height is not None else "",
            "collar_mm": collar.get("value", ""), "survival_pct": survival.get("value", ""),
            "height_basis": r["basis"], "height_notes": r["notes"], "height_source": r["citation"],
            "collar_source": collar.get("citation", ""), "survival_source": survival.get("citation", ""),
            "survival_notes": survival.get("notes", ""),
        }


def export(rows):
    output = io.StringIO(newline="")
    writer = csv.DictWriter(output, fieldnames=rows[0].keys())
    writer.writeheader()
    for row in rows:
        # Quoting alone does not prevent spreadsheet formula interpretation.
        writer.writerow({
            k: "'" + v if isinstance(v, str) and v.lstrip().startswith(("=", "+", "-", "@")) else v
            for k, v in row.items()
        })
    return output.getvalue().encode("utf-8-sig")


def review_kit(path, folders, report):
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as kit:
        for folder in folders:
            for name in ("traits.json", "growth.json", "sources.json"):
                kit.write(folder / name, f"Miyawaki/data/plants/{folder.name}/{name}")
        for pattern in ("docs/*.md", "docs/review.html", "data/establishment.json", "scripts/audit_plants.py"):
            for file in sorted(ROOT.glob(pattern)):
                kit.write(file, "Miyawaki/" + file.relative_to(ROOT).as_posix())
        kit.writestr("Miyawaki/Plant-audit.csv", report)
        kit.writestr("Miyawaki/Start here.txt", """Miyawaki plant review

Extract the ZIP first. Open docs/review.html in Edge or Chrome.
Choose one plant folder, for example data/plants/boldo.
Click a field, enter the correction and evidence, then save.
Use Plant-audit.csv to find review priorities. Editing the spreadsheet
has no effect on the plants. See docs/plant-audit.md and docs/plants.md
for study limitations, instructions and Rasgos-CL attribution.

Keep a backup. Assign one reviewer per folder and return all three
JSON files together. Copy the reviewed folder to the app's data/plants
directory and press F5 to validate and reload. The lightweight kit
omits the 3D app and screenshot gallery.
""")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plants", type=Path, default=ROOT / "data/plants")
    parser.add_argument("--rasgos", type=Path, help=f"CSV downloaded from {TABLE}")
    parser.add_argument("--csv", type=Path, help="write the review table")
    parser.add_argument("--observations", type=Path, help="compare stored design heights with field observations by year")
    parser.add_argument("--kit", type=Path, help="write a portable ZIP with the editor, plants and review table")
    args = parser.parse_args()
    table = reference(args.rasgos) if args.rasgos else None
    folders = [p for p in sorted(args.plants.iterdir()) if p.is_dir() and not p.name.startswith(".")]
    rows = [row for folder in folders for row in audit(folder, table)]
    if not rows:
        parser.error("No plant folders found")
    print(len({row["id"] for row in rows}), "plants,", len(rows), "review rows")
    print(dict(Counter(row["basis"] for row in rows)))
    if table is not None:
        print(sum(bool(row["obs"]) for row in rows), "matching Rasgos-CL values")
        print(sum(row["review_flag"] == "Low agreement" for row in rows),
              "categorical traits with agreement below 0.8")
    if args.observations:
        trials = list(observations(rows))
        if not trials:
            parser.error("No field observations found")
        args.observations.write_bytes(export(trials))
        print(len(trials), "field heights,", sum(t["comparison_only"] for t in trials), "comparison only")
    if args.csv or args.kit:
        report = export(rows)
        if args.csv:
            args.csv.write_bytes(report)
        if args.kit:
            review_kit(args.kit, folders, report)


if __name__ == "__main__":
    main()
