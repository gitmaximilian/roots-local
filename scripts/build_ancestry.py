"""Build catalog/ancestry.json: reference allele frequencies for the ancestry estimate.

Input: Ensembl REST responses (POST /variation/homo_sapiens?pops=1) for
variants of the built-in scores and the starter catalog, saved as JSON files
in one directory. Each response maps rsIDs to their record, including the
1000 Genomes phase 3 super-population frequencies.

Positions come from catalog/gwas-scores.json and catalog/starter.json, which
were checked against both reference builds when those catalogs were built.

Selection: biallelic SNPs that are not strand-symmetric (no A/T or C/G), on
the autosomes, with a frequency difference of at least MIN_DELTA between
two of AFR, EUR, EAS and SAS; the most informative first, at most one marker
per SPACING bases, at most MAX_MARKERS markers.

Usage: python3 scripts/build_ancestry.py <responses-dir>
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GROUPS = ["AFR", "EUR", "EAS", "SAS"]
MIN_DELTA = 0.25
SPACING = 250_000
MAX_MARKERS = 2500
SYMMETRIC = {frozenset("AT"), frozenset("CG")}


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


def main():
    where = positions()
    candidates = []
    for path in sorted(Path(sys.argv[1]).glob("*.json")):
        try:
            records = json.loads(path.read_text())
        except json.JSONDecodeError:
            continue
        if not isinstance(records, dict):
            continue
        for rsid, record in records.items():
            if rsid not in where or not isinstance(record, dict):
                continue
            chromosome, old, new = where[rsid]
            if chromosome not in {str(n) for n in range(1, 23)} or not old or not new:
                continue
            freqs = {}
            for p in record.get("populations", []):
                name = p.get("population", "")
                if name.startswith("1000GENOMES:phase_3:") and name.split(":")[-1] in GROUPS:
                    freqs.setdefault(name.split(":")[-1], {})[p["allele"]] = p["frequency"]
            if set(freqs) != set(GROUPS):
                continue
            alleles = set().union(*[set(f) for f in freqs.values()])
            alleles = {a for a in alleles if any(freqs[g].get(a, 0) > 0 for g in GROUPS)}
            if len(alleles) != 2 or not alleles <= set("ACGT") or frozenset(alleles) in SYMMETRIC:
                continue
            counted, other = sorted(alleles)
            values = [round(freqs[g].get(counted, 0.0), 4) for g in GROUPS]
            delta = max(values) - min(values)
            if delta < MIN_DELTA:
                continue
            candidates.append((delta, rsid, chromosome, old, new, counted, other, values))
    candidates.sort(key=lambda c: (-c[0], c[1]))
    chosen, taken = [], {}
    for delta, rsid, chromosome, old, new, counted, other, values in candidates:
        near = taken.setdefault(chromosome, [])
        if any(abs(old - p) < SPACING for p in near):
            continue
        near.append(old)
        chosen.append([rsid, chromosome, old, new, counted, other, values])
        if len(chosen) == MAX_MARKERS:
            break
    chosen.sort(key=lambda v: (int(v[1]), v[2]))
    out = {
        "release": "1000 Genomes phase 3 via Ensembl REST, December 2026",
        "groups": GROUPS,
        "variants": chosen,
    }
    (ROOT / "catalog/ancestry.json").write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"{len(candidates)} candidates, {len(chosen)} markers")


if __name__ == "__main__":
    main()
