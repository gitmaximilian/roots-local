"""Build catalog/ancestry.json: reference allele frequencies for the ancestry estimate.

Input: Ensembl REST responses (POST /variation/homo_sapiens?pops=1) for
variants of the built-in scores and the starter catalog, saved as JSON files
in one or more directories. Each response maps rsIDs to their record,
including the 1000 Genomes phase 3 population frequencies.

Positions come from catalog/gwas-scores.json and catalog/starter.json, which
were checked against both reference builds when those catalogs were built.

Two marker sets:

- world: AFR, EUR, EAS and SAS super-populations. Biallelic autosomal SNPs that
  are not strand-symmetric (no A/T or C/G), with a frequency difference of at
  least WORLD_DELTA between two groups; the most informative first, at most one
  marker per SPACING bases, at most WORLD_MAX markers.
- europe: North-West Europe (CEU and GBR), Finland (FIN) and Southern Europe
  (IBS and TSI), with a difference of at least EUROPE_DELTA, same spacing, at
  most EUROPE_MAX markers.

The range scale of each set comes from scripts/calibrate_ancestry.py and is
kept when the file is rebuilt.

Usage: python3 scripts/build_ancestry.py <responses-dir> [<responses-dir> ...]
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "catalog/ancestry.json"
WORLD = ["AFR", "EUR", "EAS", "SAS"]
EUROPE = {"NWE": ["CEU", "GBR"], "FIN": ["FIN"], "SEU": ["IBS", "TSI"]}
# 1000 Genomes phase 3 sample sizes, to weight the populations of a group.
SIZES = {"CEU": 99, "GBR": 91, "FIN": 99, "IBS": 107, "TSI": 107}
WORLD_DELTA = 0.2
EUROPE_DELTA = 0.08
SPACING = 100_000
WORLD_MAX = 6000
EUROPE_MAX = 4000
SYMMETRIC = {frozenset("AT"), frozenset("CG")}
NEEDED = set(WORLD) | {p for parts in EUROPE.values() for p in parts}


def positions():
    out = {}
    gwas = json.loads((ROOT / "catalog/gwas-scores.json").read_text())
    for trait in gwas["traits"]:
        for v in trait["variants"]:
            out[v[0]] = (v[1], v[2], v[3])
    starter = json.loads((ROOT / "catalog/starter.json").read_text())
    for m in starter["markers"]:
        out.setdefault(m[0], (m[2], m[3], m[4]))
    return out


def records(directories):
    for directory in directories:
        for path in sorted(Path(directory).glob("*.json")):
            try:
                data = json.loads(path.read_text())
            except json.JSONDecodeError:
                continue
            if isinstance(data, dict):
                for rsid, record in data.items():
                    if isinstance(record, dict):
                        yield rsid, record


def select(candidates, maximum):
    candidates.sort(key=lambda c: (-c[0], c[1][0]))
    chosen, taken = [], {}
    for _, variant in candidates:
        near = taken.setdefault(variant[1], [])
        if any(abs(variant[2] - p) < SPACING for p in near):
            continue
        near.append(variant[2])
        chosen.append(variant)
        if len(chosen) == maximum:
            break
    chosen.sort(key=lambda v: (int(v[1]), v[2]))
    return chosen


def main():
    where = positions()
    world, europe, seen = [], [], set()
    for rsid, record in records(sys.argv[1:]):
        if rsid in seen or rsid not in where:
            continue
        seen.add(rsid)
        chromosome, old, new = where[rsid]
        if chromosome not in {str(n) for n in range(1, 23)} or not old or not new:
            continue
        freqs = {}
        for p in record.get("populations", []):
            name = p.get("population", "")
            if name.startswith("1000GENOMES:phase_3:") and name.split(":")[-1] in NEEDED:
                freqs.setdefault(name.split(":")[-1], {})[p["allele"]] = p["frequency"]
        if set(freqs) != NEEDED:
            continue
        alleles = {a for f in freqs.values() for a, value in f.items() if value > 0}
        if len(alleles) != 2 or not alleles <= set("ACGT") or frozenset(alleles) in SYMMETRIC:
            continue
        counted, other = sorted(alleles)
        values = [round(freqs[g].get(counted, 0.0), 4) for g in WORLD]
        delta = max(values) - min(values)
        if delta >= WORLD_DELTA:
            world.append((delta, [rsid, chromosome, old, new, counted, other, values]))
        parts = []
        for pops in EUROPE.values():
            total = sum(SIZES[p] for p in pops)
            parts.append(round(sum(freqs[p].get(counted, 0.0) * SIZES[p] for p in pops) / total, 4))
        delta = max(parts) - min(parts)
        if delta >= EUROPE_DELTA:
            europe.append((delta, [rsid, chromosome, old, new, counted, other, parts]))
    previous = json.loads(OUT.read_text()) if OUT.exists() else {}
    out = {
        "release": "1000 Genomes phase 3 via Ensembl REST, December 2026",
        "groups": WORLD,
        "scale": previous.get("scale", 1.0),
        "variants": select(world, WORLD_MAX),
        "europe": {
            "groups": list(EUROPE),
            "scale": (previous.get("europe") or {}).get("scale", 1.0),
            "variants": select(europe, EUROPE_MAX),
        },
    }
    OUT.write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"{len(seen)} records, world {len(world)} candidates -> {len(out['variants'])} markers, "
          f"europe {len(europe)} candidates -> {len(out['europe']['variants'])} markers")


if __name__ == "__main__":
    main()
