"""Write fixtures/synthetic-myheritage.txt, the built-in example profile.

The example belongs to no real person. It is built so that it shows what the
app can read from a full chip file:

- every catalog rule has a genotype, drawn from the European gnomAD genome
  frequency with a fixed seed (rows already in the fixture keep their call, so
  results that tests and screenshots name stay the same);
- the variants of every genetic score, drawn from their study frequency;
- ancestry: 90 % North-West European and 10 % South Asian at the world
  markers, North-West European at the European regional markers;
- a male X pattern (one X copy) outside the pseudoautosomal regions;
- haplogroups: Y calls at tree SNPs of catalog/haplogroups.json, derived on
  the path to Y_HAPLOGROUP and ancestral elsewhere, and mitochondrial calls
  with the differences of MT_HAPLOGROUP from rCRS, as a chip reads them;
- filler positions so the genome-wide diversity measure has enough calls, with
  three planted runs of homozygosity.

Synthetic X, Y and filler rows use ids starting with "i", as chip vendors do
for their own probes, and do not claim to be real dbSNP variants.

Usage: python3 scripts/make_example.py
"""
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "fixtures/synthetic-myheritage.txt"
MIX = {"EUR": 0.9, "SAS": 0.1}
AUTOSOMAL_TARGET = 120_000
X_CALLS, Y_CALLS, MT_CALLS = 900, 1_200, 1_000
Y_HAPLOGROUP, MT_HAPLOGROUP = "R-P312", "U5a1"
# GRCh37 chromosome lengths, for filler positions.
LENGTHS = [249250621, 243199373, 198022430, 191154276, 180915260, 171115067, 159138663, 146364022,
           141213431, 135534747, 135006516, 133851895, 115169878, 107349540, 102531392, 90354753,
           81195210, 78077248, 59128983, 63025520, 48129895, 51304566]
X_LENGTH, Y_LENGTH = 155270560, 59373566
X_PAR = [(60_001, 2_699_520), (154_931_044, 155_260_560)]
# Runs of homozygosity (chromosome, start, end), typical of distant shared ancestors.
RUNS = [("3", 40_000_000, 47_500_000), ("11", 70_000_000, 74_000_000), ("18", 30_000_000, 33_000_000)]
# Calls fixed by hand so the example shows a calm but varied profile: no rare
# high-risk genotypes, a few results that suggest a step.
FIXED = {
    "rs429358": "TT", "rs7412": "CC",          # APOE e3/e3
    "rs28929474": "CC",                         # SERPINA1 no Z allele
    "rs2187668": "CC", "rs7454108": "TT",       # no coeliac HLA type
    "rs4349859": "GG",                          # no HLA-B27 tag
    "rs3918290": "CC", "rs55886062": "AA",      # DPYD typical
    "rs4244285": "AG", "rs12248560": "CC",      # CYP2C19 intermediate
    "rs1061170": "CT",                          # CFH one copy
    "rs1799853": "CC", "rs1057910": "AC",       # CYP2C9 *1/*3: the pass asks to check doses
    "rs9923231": "CT",                          # VKORC1 one copy
}


def main():
    rng = random.Random(20261212)
    starter = json.loads((ROOT / "catalog/starter.json").read_text())
    freqs = json.loads((ROOT / "scripts/plain_content/allele_frequencies.json").read_text())
    ancestry = json.loads((ROOT / "catalog/ancestry.json").read_text())
    scores = json.loads((ROOT / "catalog/gwas-scores.json").read_text())

    old = {}
    for line in FIXTURE.read_text().splitlines():
        if line.startswith("rs") or line.startswith("i"):
            rsid, chromosome, position, call = line.split(",")
            old[rsid] = call
    rows, taken, ids = [], set(), set()

    def add(rsid, chromosome, position, call):
        if rsid in ids or (chromosome, position) in taken:
            return
        taken.add((chromosome, position))
        ids.add(rsid)
        rows.append((rsid, chromosome, position, call))

    def draw(a, b, p):
        """Genotype with p the frequency of allele a."""
        copies = sum(rng.random() < p for _ in range(2))
        return "".join(sorted(a * copies + b * (2 - copies)))

    # Catalog rules first.
    for rsid, _gene, chromosome, g37, _g38, alleles in starter["markers"]:
        if rsid in FIXED:
            call = FIXED[rsid]
        elif rsid in old:
            call = old[rsid]
        else:
            # New markers draw from their own generator, so the rest of the
            # example stays as it was.
            own = random.Random(rsid)
            a, b = alleles[0], alleles[1]
            nfe = freqs[rsid].get("gnomADg:nfe") or freqs[rsid]["1000GENOMES:phase_3:EUR"]
            p = nfe.get(a, 0.0)
            # The example is male: one X copy, written as two equal letters.
            if chromosome == "X":
                call = (a if own.random() < p else b) * 2
            else:
                copies = sum(own.random() < p for _ in range(2))
                call = "".join(sorted(a * copies + b * (2 - copies)))
        add(rsid, chromosome, g37, call)
    rule_ids = {r[0] for r in rows}

    # Genetic scores.
    for trait in scores["traits"]:
        for v in json.loads(trait["variants"]) if isinstance(trait["variants"], str) else trait["variants"]:
            rsid, chromosome, g37, _g38, effect, other, _beta, freq = v[:8]
            if rsid in rule_ids or not g37:
                continue
            add(rsid, chromosome, g37, draw(effect, other, freq))

    # Ancestry.
    groups = ancestry["groups"]
    for v in ancestry["variants"]:
        p = sum(share * v[6][groups.index(g)] for g, share in MIX.items())
        add(v[0], v[1], v[2], draw(v[4], v[5], p))
    europe = ancestry["regions"]["EUR"]
    nwe = europe["groups"].index("NWE")
    for v in europe["variants"]:
        add(v[0], v[1], v[2], draw(v[4], v[5], v[6][nwe]))

    # Filler up to a typical chip density.
    autosomal = sum(1 for r in rows if r[1] not in ("X", "Y", "MT"))
    total = sum(LENGTHS)
    serial = 700_000
    while autosomal < AUTOSOMAL_TARGET:
        x = rng.randrange(total)
        for i, length in enumerate(LENGTHS):
            if x < length:
                break
            x -= length
        chromosome, position = str(i + 1), x + 1
        if (chromosome, position) in taken:
            continue
        serial += 1
        a, b = rng.sample("ACGT", 2)
        add(f"i{serial}", chromosome, position, draw(a, b, rng.uniform(0.05, 0.95)))
        autosomal += 1

    # One X copy: homozygous calls outside the pseudoautosomal regions; Y calls.
    for _ in range(X_CALLS):
        position = rng.randrange(2_700_000, 154_900_000)
        serial += 1
        base = rng.choice("ACGT")
        add(f"i{serial}", "X", position, base * 2)
    trees = json.loads((ROOT / "catalog/haplogroups.json").read_text())

    def path(nodes, name):
        index = next(i for i, n in enumerate(nodes) if n[0] == name)
        out = set()
        while index >= 0:
            out.add(index)
            index = nodes[index][1]
        return out

    y_nodes = trees["y"]["nodes"]
    y_path = path(y_nodes, Y_HAPLOGROUP)
    snps = [(i in y_path, s) for i, n in enumerate(y_nodes) for s in n[2] if s[0]]
    chosen = [x for x in snps if x[0]] + rng.sample([x for x in snps if not x[0]], Y_CALLS)
    for derived, (g37, _g38, bases) in sorted(chosen, key=lambda x: x[1][0]):
        serial += 1
        add(f"i{serial}", "Y", g37, bases[1 if derived else 0] * 2)
    mt = trees["mt"]
    rcrs = mt["rcrs"]
    state = {}
    for i in sorted(path(mt["nodes"], MT_HAPLOGROUP)):
        for change in mt["nodes"][i][2]:
            state[int(change[:-1])] = change[-1]
    positions = sorted({int(c[:-1]) for n in mt["nodes"] for c in n[2]})
    for position in sorted(set(rng.sample(positions, MT_CALLS)) | set(state)):
        serial += 1
        add(f"i{serial}", "MT", position, state.get(position, rcrs[position - 1]) * 2)

    # Runs of homozygosity: every non-rule call inside a run becomes homozygous.
    out = []
    for rsid, chromosome, position, call in rows:
        if rsid not in rule_ids and len(call) == 2 and any(
                chromosome == c and start <= position <= end for c, start, end in RUNS):
            call = call[0] * 2
        out.append((rsid, chromosome, position, call))

    order = {str(i): i for i in range(1, 23)} | {"X": 23, "Y": 24, "MT": 25}
    rule_rows = [r for r in out if r[0] in rule_ids]
    other = sorted((r for r in out if r[0] not in rule_ids), key=lambda r: (order[r[1]], r[2]))
    header = ["# Synthetic example raw data (no real person)", "# reference=GRCh37", "RSID,CHROMOSOME,POSITION,RESULT"]
    # The no-call row shows how the app counts missing genotypes.
    body = [",".join(map(str, r)) for r in rule_rows] + ["rs0000001,1,1000000,--"] + [",".join(map(str, r)) for r in other]
    FIXTURE.write_text("\n".join(header + body) + "\n")
    print(f"{len(rule_rows)} rule rows, {len(other)} other rows, {sum(1 for r in other if r[1] not in ('X', 'Y'))} autosomal")


if __name__ == "__main__":
    main()
