"""Build catalog/haplogroups.json: the mitochondrial and Y trees for the app.

Maternal line (mt): PhyloTree Build 17 in the rCRS form that Haplogrep 3
uses (phylotree-rcrs 17.3, github.com/genepi/phylotree-rcrs-17). The tree
file is rooted at the reference sequence itself (H2a2a1): every haplogroup
lists the bases in which it differs from its parent there, so following the
path from the root gives its expected differences from rCRS. A poly ending in
"!" returns the position to the rCRS base. The output hangs from the African
root again, every haplogroup with its changes from its real parent. Only single-base changes are kept;
chips do not call insertions and deletions. The hotspots that Haplogrep
ignores are left out, and the weights are Haplogrep's phylogenetic weights.

Paternal line (Y): the YFull YTree (CC BY 4.0, github.com/YFullTeam/YTree)
for the branches that formed at least MIN_AGE years ago, with the positions
and the ancestral and derived base of each SNP from YBrowse (ybrowse.org):
GRCh38 from the current list, GRCh37 by lifting over with the UCSC
hg38ToHg19 chain (one aligned block, same strand). A SNP is kept only when its
name has one position; per branch at most PER_NODE SNPs, those with a GRCh37
position and an old ISOGG-style name first, because chips report GRCh37
positions of such SNPs.

Inputs (not in git):
  output/qa/haplogrep/phylotree-rcrs-17.3.zip  (pinned by SHA-256 in classify_mtdna.py)
  data/ytree/current_tree.json, current_version.txt   (YFull YTree)
  data/ytree/snps_hg38.vcf.gz                        (YBrowse)
  data/ytree/hg38ToHg19.over.chain.gz                (UCSC)
  data/ytree/exclude.json   SNPs that disagree with 1000 Genomes men (scripts/check_y_tree.py);
                            ROOTS_Y_EXCLUDE names another file, for the holdout check

Usage: python3 scripts/build_haplogroups.py
"""
import gzip
import hashlib
import json
import re
import xml.etree.ElementTree as ET
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
TREE_ZIP = ROOT / "output/qa/haplogrep/phylotree-rcrs-17.3.zip"
TREE_SHA256 = "5278133257f519fb94572eb9e6266ea24b34546cab32f26587700291e0103736"
YTREE = ROOT / "data/ytree"
OUT = ROOT / "catalog/haplogroups.json"
EXCLUDE = Path(__import__("os").environ.get("ROOTS_Y_EXCLUDE", YTREE / "exclude.json"))
MIN_AGE = 3000
PER_NODE = 3
SNV = re.compile(r"^(\d+)([ACGT])(!?)$")


def mt():
    raw = TREE_ZIP.read_bytes()
    if hashlib.sha256(raw).hexdigest() != TREE_SHA256:
        raise SystemExit("phylotree-rcrs-17.3.zip does not match the pinned SHA-256")
    with ZipFile(TREE_ZIP) as archive:
        root = ET.fromstring(archive.read("tree.xml"))
        weights_text = archive.read("weights.txt").decode()
        fasta = archive.read("rcrs.fasta").decode()
        config = archive.read("tree.yaml").decode()
    rcrs = "".join(line.strip() for line in fasta.splitlines() if not line.startswith(">")).upper()
    assert len(rcrs) == 16569, len(rcrs)
    hotspots = set(re.findall(r'^\s*-\s*"(\d+[ACGT])"\s*$', config, re.M))
    weights = {}
    for line in weights_text.splitlines():
        fields = line.split("\t")
        if len(fields) >= 2 and SNV.match(fields[0]):
            weights[fields[0]] = float(fields[1])
    nodes = []

    def walk(element, parent):
        details = element.find("details")
        changes = []
        for poly in (details.findall("poly") if details is not None else []):
            match = SNV.match((poly.text or "").strip())
            if not match:
                continue
            position, base, back = int(match[1]), match[2], match[3]
            if f"{position}{base}" in hotspots:
                continue
            # A back mutation returns the position to the rCRS base.
            changes.append(f"{position}{rcrs[position - 1] if back else base}")
        index = len(nodes)
        nodes.append([element.get("name"), parent, changes])
        for child in element.findall("haplogroup"):
            walk(child, index)

    (top,) = root.findall("haplogroup")
    walk(top, -1)
    nodes = reroot(nodes, rcrs)
    used = {c for _, _, changes in nodes for c in changes}
    return {
        "release": "PhyloTree Build 17 (rCRS form of Haplogrep 3, tree 17.3)",
        "rcrs": rcrs,
        "nodes": nodes,
        "weights": {k: v for k, v in sorted(weights.items()) if k in used},
    }


def reroot(nodes, rcrs):
    """The same tree rooted near mt-MRCA, each node with its changes from its real parent.

    In the file the tree hangs from rCRS (H2a2a1), so the ancestors of H
    appear as its descendants. The expected differences from rCRS of every
    node are followed down the file's tree; the real parent of a node on the
    path from rCRS to the root is its neighbour on that path towards the root.
    A change to the rCRS base marks a position that returns to the reference.
    """
    expected = []
    for name, parent, changes in nodes:
        state = dict(expected[parent]) if parent >= 0 else {}
        for change in changes:
            position, base = int(change[:-1]), change[-1]
            if base == rcrs[position - 1]:
                state.pop(position, None)
            else:
                state[position] = base
        expected.append(state)
    names = [n[0] for n in nodes]
    # The file has no mt-MRCA node; the root lies on the branch between L0
    # and L1'2'3'4'5'6, so the tree hangs from L1'2'3'4'5'6 with L0 below it.
    # Only the display order depends on this, not the expected differences.
    top = names.index("L1'2'3'4'5'6")
    parent = [n[1] for n in nodes]
    path = [top]
    while parent[path[-1]] >= 0:
        path.append(parent[path[-1]])
    real = parent[:]
    for child, up in zip(path, path[1:]):
        real[up] = child
    real[top] = -1
    children = {}
    for i, p in enumerate(real):
        children.setdefault(p, []).append(i)
    order, stack = [], [top]
    while stack:
        i = stack.pop()
        order.append(i)
        stack.extend(reversed(children.get(i, [])))
    index = {old: new for new, old in enumerate(order)}
    out = []
    for i in order:
        before = expected[real[i]] if real[i] >= 0 else {}
        after = expected[i]
        changed = sorted(set(before) | set(after))
        diff = [f"{p}{after.get(p, rcrs[p - 1])}" for p in changed if before.get(p) != after.get(p)]
        out.append([names[i], index[real[i]] if real[i] >= 0 else -1, diff])
    return out


def ybrowse():
    """SNP name -> (GRCh38 position, ancestral base, derived base), names with one position only."""
    out = {}
    with gzip.open(YTREE / "snps_hg38.vcf.gz", "rt") as handle:
        for line in handle:
            if line.startswith("#"):
                continue
            fields = line.split("\t", 8)
            ref, alt = fields[3], fields[4]
            if len(ref) != 1 or len(alt) != 1 or ref not in "ACGT" or alt not in "ACGT":
                continue
            info = dict(x.split("=", 1) for x in fields[7].split(";") if "=" in x)
            ancestral = info.get("AA")
            if ancestral not in (ref, alt):
                continue
            derived = alt if ancestral == ref else ref
            for name in fields[2].split(","):
                out.setdefault(name.strip(), set()).add((int(fields[1]), ancestral, derived))
    return {name: next(iter(v)) for name, v in out.items() if len(v) == 1}


def lift_blocks():
    """Aligned chrY blocks of the UCSC hg38ToHg19 chain: (hg38 start, end, hg19 start, strand, size)."""
    blocks = []
    with gzip.open(YTREE / "hg38ToHg19.over.chain.gz", "rt") as handle:
        keep = False
        for line in handle:
            fields = line.split()
            if not fields:
                continue
            if fields[0] == "chain":
                keep = fields[2] == "chrY" and fields[7] == "chrY"
                t, q, strand, size = int(fields[5]), int(fields[10]), fields[9], int(fields[8])
                continue
            if not keep:
                continue
            length = int(fields[0])
            blocks.append((t, t + length, q, strand, size))
            if len(fields) == 3:
                t += length + int(fields[1])
                q += length + int(fields[2])
    blocks.sort()
    return blocks


def lift(blocks, starts, position):
    """GRCh37 position and strand for a GRCh38 position, or None outside one aligned block."""
    import bisect
    i = bisect.bisect_right(starts, position - 1) - 1
    hits = []
    for t, end, q, strand, size in blocks[max(i - 2, 0):i + 3]:
        if t <= position - 1 < end:
            offset = q + position - 1 - t
            hits.append((offset + 1 if strand == "+" else size - offset, strand))
    return hits[0] if len(hits) == 1 else None


COMPLEMENT = str.maketrans("ACGT", "TGCA")
# Chip makers took their Y SNPs from the ISOGG tree, whose oldest names have these prefixes.
CLASSIC = ("M", "P", "L", "U", "V", "Z", "S", "CTS", "PF", "F")


def classic(name):
    prefix = re.match(r"[A-Z]+", name)
    return prefix is not None and prefix[0] in CLASSIC


def y():
    tree = json.loads((YTREE / "current_tree.json").read_text())
    version = (YTREE / "current_version.txt").read_text().strip()
    grch38 = ybrowse()
    excluded = set(json.loads(EXCLUDE.read_text())) if EXCLUDE.exists() else set()
    blocks = lift_blocks()
    starts = [b[0] for b in blocks]
    nodes, stats = [], {"kept": 0, "both": 0, "unlifted": 0}
    claimed = set()

    def known(value):
        return value if isinstance(value, (int, float)) and value > 0 else None

    def walk(node, parent, parent_tmrca=None):
        # A branch forms when its parent's line splits; YFull gives 0 or "-"
        # where it has no estimate, then the parent's TMRCA stands in.
        age = known(node.get("formed")) or parent_tmrca
        if parent >= 0 and age is not None and age < MIN_AGE:
            return
        own = (node.get("id") or "").split("-")[-1]
        snps = []
        for group in filter(None, (s.strip() for s in node.get("snps", "").split(","))):
            names = [n.strip() for n in group.split("/") if n.strip()]
            hit = next((n for n in names if n in grch38), None)
            if not hit:
                continue
            pos38, ancestral, derived = grch38[hit]
            if pos38 in claimed or pos38 in excluded:
                continue
            lifted = lift(blocks, starts, pos38)
            pos37 = 0
            if lifted:
                pos37 = lifted[0]
                if lifted[1] == "-":
                    pos37 = 0
            else:
                stats["unlifted"] += 1
            snps.append((own not in names, pos37 == 0, not any(classic(n) for n in names), hit,
                         [pos37, pos38, ancestral + derived]))
        snps.sort(key=lambda s: s[:4])
        kept = [s[4] for s in snps[:PER_NODE]]
        claimed.update(s[1] for s in kept)
        stats["kept"] += len(kept)
        stats["both"] += sum(1 for s in kept if s[0] > 0)
        index = len(nodes)
        nodes.append([node.get("id") or "Y-Adam", parent, kept])
        for child in node.get("children", []):
            walk(child, index, known(node.get("tmrca")))

    walk(tree, -1)
    print(f"y: {len(nodes)} branches formed at least {MIN_AGE} years ago or undated, {stats['kept']} SNPs, "
          f"{stats['both']} with a GRCh37 position; {stats['unlifted']} positions outside the chain")
    return {
        "release": f"YFull YTree v{version} (CC BY 4.0, shortened to branches older than "
                   f"{MIN_AGE:,} years), GRCh38 positions from YBrowse, GRCh37 by the UCSC hg38ToHg19 chain",
        "min_age": MIN_AGE,
        "nodes": nodes,
    }


def main():
    out = {"mt": mt(), "y": y()}
    print(f"mt: {len(out['mt']['nodes'])} haplogroups, "
          f"{len({c for n in out['mt']['nodes'] for c in n[2]})} changes")
    OUT.write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"{OUT.relative_to(ROOT)}: {OUT.stat().st_size / 1e6:.2f} MB")


if __name__ == "__main__":
    main()
