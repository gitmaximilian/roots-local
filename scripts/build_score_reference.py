"""Build catalog/score-reference.json: effect-allele frequencies per world group.

The genetic scores compare a person with the distribution expected from
allele frequencies. The GWAS frequency describes the study population, mostly
European, so a person of other ancestry lands off-centre for reasons that have
nothing to do with the trait. With a frequency per world group, the app mixes
the groups by the person's own ancestry estimate and compares with people of
the same mix.

Source: allele counts from the gnomAD v3.1.2 HGDP + 1000 Genomes callset
(scripts/fetch_gnomad_hgdp.py scores). Groups as in catalog/ancestry.json:
Africa, Europe, East Asia and South Asia from the 1000 Genomes populations,
the Middle East and the Americas from HGDP (GROUPS). A group frequency pools
the allele counts of its populations. Variants without a PASS row, or with
fewer than MIN_AN alleles in any group, keep the study frequency in the app.

Output: {"release", "groups", "variants": {rsid: [counted allele, [f per group]]}}
Usage: python3 scripts/build_score_reference.py
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "data/gnomad-hgdp/scores"
OUT = ROOT / "catalog/score-reference.json"
GROUPS = {
    "AFR": ["yri", "esn", "gwd", "msl", "lwk"],
    "EUR": ["ceu", "gbr", "fin", "ibs", "tsi"],
    "EAS": ["chb", "chs", "jpt", "cdx", "khv"],
    "SAS": ["gih", "pjl", "beb", "stu", "itu"],
    "MID": ["bedouin", "druze", "palestinian"],
    "AMR": ["maya", "pima", "karitiana", "surui", "colombian"],
}
MIN_AN = 40


def group_frequencies(pops):
    out = []
    for members in GROUPS.values():
        ac = sum(pops.get(p, [0, 0])[0] for p in members)
        an = sum(pops.get(p, [0, 0])[1] for p in members)
        if an < MIN_AN:
            return None
        out.append(round(ac / an, 3))
    return out


def main():
    scores = json.loads((ROOT / "catalog/gwas-scores.json").read_text())
    wanted = {v[0]: {v[4], v[5]} for t in scores["traits"] for v in t["variants"]}
    found = {}
    for path in sorted(SOURCE.glob("*.json")):
        found.update(json.loads(path.read_text()))
    variants = {}
    for rsid, record in sorted(found.items()):
        if rsid not in wanted or {record["ref"], record["alt"]} != wanted[rsid]:
            continue
        freqs = group_frequencies(record["pops"])
        if freqs is not None:
            variants[rsid] = [record["alt"], freqs]
    out = {
        "release": "gnomAD v3.1.2 HGDP + 1000 Genomes high-coverage genomes",
        "groups": list(GROUPS),
        "variants": variants,
    }
    OUT.write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"{len(variants)} of {len(wanted)} score variants with frequencies in all groups; "
          f"{OUT.stat().st_size / 1e6:.2f} MB")


if __name__ == "__main__":
    main()
