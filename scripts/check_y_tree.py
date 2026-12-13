"""Find Y tree SNPs that disagree with 1000 Genomes men; build_haplogroups.py leaves them out.

Input: catalog/haplogroups.json (built without exclusions first) and the
1000 Genomes phase 3 chrY genotypes of 1,233 men (GRCh37):
  data/y1000/ALL.chrY.phase3_integrated_v2b.20130502.genotypes.vcf.gz

Each man is placed with every tree SNP the file holds, by the rule the app
uses (most derived minus ancestral calls on the path, shallowest on a tie).
A SNP is unreliable when its two bases do not match the file, or when men
outside its branch carry the derived base or men inside it the ancestral base
(a repeated or reversed mutation, or a wrong position). Such SNPs mislead
chips most, which test only a few SNPs per path.

Output: data/ytree/exclude.json, a list of GRCh38 positions. Run it and
build_haplogroups.py in turn until no SNP is added.
Usage: python3 scripts/check_y_tree.py [--holdout labels.json --out path]
With --holdout, the men listed in the file are left out of the check, so they
can test the result fairly.
"""
import argparse
import gzip
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VCF = ROOT / "data/y1000/ALL.chrY.phase3_integrated_v2b.20130502.genotypes.vcf.gz"
OUT = ROOT / "data/ytree/exclude.json"
# Men who contradict a SNP before it is dropped; one may be a genotype error.
LIMIT = 2


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--holdout", type=Path)
    parser.add_argument("--out", type=Path, default=OUT)
    args = parser.parse_args()
    held = set(json.loads(args.holdout.read_text())) if args.holdout else set()
    out = args.out
    tree = json.loads((ROOT / "catalog/haplogroups.json").read_text())["y"]["nodes"]
    parent = [n[1] for n in tree]
    by37 = {}
    for i, node in enumerate(tree):
        for p37, p38, bases in node[2]:
            if p37:
                by37[p37] = (i, p38, bases)
    # Earlier runs are kept: a rebuilt tree brings in other SNPs, which are checked next.
    exclude = set(json.loads(out.read_text())) if out.exists() else set()
    sites, samples = [], None
    with gzip.open(VCF, "rt") as handle:
        for line in handle:
            if line.startswith("##"):
                continue
            fields = line.rstrip("\n").split("\t")
            if line.startswith("#"):
                samples = fields[9:]
                keep = [i for i, name in enumerate(samples) if name not in held]
                samples = [samples[i] for i in keep]
                continue
            position = int(fields[1])
            if position not in by37:
                continue
            node, p38, bases = by37[position]
            if {fields[3], fields[4]} != set(bases):
                exclude.add(p38)
                continue
            calls = []
            genotypes = fields[9:]
            for g in (genotypes[i] for i in keep):
                if g.startswith("."):
                    calls.append(None)
                else:
                    base = fields[3] if g[0] == "0" else fields[4]
                    calls.append(base == bases[1])
            sites.append((node, p38, calls))
    # Place every man with all reliable-looking sites.
    n = len(samples)
    counts = [[0] * len(tree) for _ in range(n)]
    for node, _, calls in sites:
        for s, derived in enumerate(calls):
            if derived is not None:
                counts[s][node] += 1 if derived else -1
    placed = []
    for s in range(n):
        score = [0] * len(tree)
        depth = [0] * len(tree)
        best = 0
        for i in range(len(tree)):
            p = parent[i]
            score[i] = (score[p] if p >= 0 else 0) + counts[s][i]
            depth[i] = depth[p] + 1 if p >= 0 else 0
            if score[i] > score[best] or (score[i] == score[best] and depth[i] < depth[best]):
                best = i
        chain = set()
        i = best
        while i >= 0:
            chain.add(i)
            i = parent[i]
        placed.append((best, chain))
    # Subtree membership: node -> set of its ancestors, computed on demand.
    ancestors = {}

    def above(i):
        if i not in ancestors:
            out, j = set(), i
            while j >= 0:
                out.add(j)
                j = parent[j]
            ancestors[i] = out
        return ancestors[i]

    for node, p38, calls in sites:
        against = 0
        for s, derived in enumerate(calls):
            if derived is None:
                continue
            best, chain = placed[s]
            inside = node in above(best)
            # Placed above the branch: the man's data cannot tell; not counted.
            if not inside and best in above(node):
                continue
            if derived != inside:
                against += 1
        if against >= LIMIT:
            exclude.add(p38)
    out.write_text(json.dumps(sorted(exclude)) + "\n")
    print(f"{len(sites)} tree SNPs in 1000 Genomes, {n} men; {len(exclude)} SNPs excluded")


if __name__ == "__main__":
    main()
