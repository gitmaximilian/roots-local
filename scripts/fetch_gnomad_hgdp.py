"""Read allele counts of the 78 HGDP and 1000 Genomes populations from gnomAD.

Source: the gnomAD v3.1.2 HGDP + 1000 Genomes high-coverage callset (4,151
genomes, GRCh38), one block-gzipped VCF per chromosome on Google Cloud
Storage. Each row carries AC_<population> and AN_<population> in its INFO
field. The files hold about 2 TB, so this script never downloads them: it
reads the tabix index, finds each wanted position with a few HTTP range
requests (interpolation search between the index offsets) and keeps only the
counts of the matching SNP.

Input: a JSON list of [id, chromosome, GRCh38 position, allele, allele] or a
named target set (ancestry, scores). Output: one JSON file per batch in
data/gnomad-hgdp/<set>/, resumable. A record is
{id: {"ref": a, "alt": b, "pops": {pop: [alt count, allele number]}}}; only
rows with FILTER PASS are kept.

Usage:
  python3 scripts/fetch_gnomad_hgdp.py ancestry
  python3 scripts/fetch_gnomad_hgdp.py scores
"""
import gzip
import json
import re
import struct
import sys
import time
import urllib.error
import urllib.request
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data/gnomad-hgdp"
BASE = ("https://storage.googleapis.com/gcp-public-data--gnomad/release/3.1.2/vcf/genomes/"
        "gnomad.genomes.v3.1.2.hgdp_tgp.chr{}.vcf.bgz")
PROBE = 160 * 1024
BATCH = 250
WORKERS = 48
BLOCK = re.compile(rb"\x1f\x8b\x08\x04\x00\x00\x00\x00\x00\xff\x06\x00BC\x02\x00")
COUNT = re.compile(r"(?:^|;)A([CN])_([a-z]+)=(\d+)(?=;|$)")


def fetch(url, start, end):
    for attempt in range(8):
        try:
            request = urllib.request.Request(url, headers={"Range": f"bytes={start}-{end - 1}"})
            with urllib.request.urlopen(request, timeout=120) as response:
                return response.read()
        except (urllib.error.URLError, TimeoutError, ConnectionError):
            time.sleep(3 * (attempt + 1))
    raise RuntimeError(f"no answer from {url} at {start}")


def linear_index(chromosome):
    """Virtual file offset of the first record in each 16 kb window."""
    path = OUT / "tbi" / f"chr{chromosome}.tbi"
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(BASE.format(chromosome) + ".tbi", timeout=300) as response:
            path.write_bytes(response.read())
    data = gzip.decompress(path.read_bytes())
    assert data[:4] == b"TBI\x01"
    n_ref = struct.unpack_from("<i", data, 4)[0]
    l_nm = struct.unpack_from("<i", data, 32)[0]
    names = data[36:36 + l_nm].split(b"\0")[:n_ref]
    at = 36 + l_nm
    for name in names:
        n_bin = struct.unpack_from("<i", data, at)[0]
        at += 4
        for _ in range(n_bin):
            _, n_chunk = struct.unpack_from("<Ii", data, at)
            at += 8 + 16 * n_chunk
        n_intv = struct.unpack_from("<i", data, at)[0]
        offsets = list(struct.unpack_from(f"<{n_intv}Q", data, at + 4))
        at += 4 + 8 * n_intv
        if name == f"chr{chromosome}".encode():
            return offsets
    raise ValueError(f"chr{chromosome} not in index")


def lines_at(url, offset):
    """Complete VCF rows in the blocks starting at or after a compressed offset."""
    raw = fetch(url, offset, offset + PROBE)
    first = BLOCK.search(raw)
    if not first:
        return offset + len(raw), []
    at, text = first.start(), bytearray()
    start = offset + at
    while at + 18 <= len(raw):
        size = struct.unpack_from("<H", raw, at + 16)[0] + 1
        if at + size > len(raw):
            break
        text += zlib.decompress(raw[at + 18:at + size - 8], -15)
        at += size
    rows = bytes(text).split(b"\n")
    rows = rows[1:-1] if start > 0 else rows[:-1]
    out = []
    for row in rows:
        if row.startswith(b"#"):
            continue
        head = row[:200000].split(b"\t", 8)
        out.append((int(head[1]), head))
    return start, out


def counts(head):
    pops = {}
    for kind, pop, value in COUNT.findall(head[7].decode()):
        pops.setdefault(pop, [0, 0])["CN".index(kind)] = int(value)
    return {pop: pair for pop, pair in pops.items() if pop not in {"raw", "gnomad"}}


def find(chromosome, offsets, position, alleles):
    """The row of a SNP with the given alleles, or None."""
    url = BASE.format(chromosome)
    window = (position - 1) >> 14
    if window >= len(offsets):
        return None
    low = offsets[window] >> 16
    later = [o >> 16 for o in offsets[window + 1:window + 64] if o >> 16 > low]
    high = later[0] + 65536 if later else low + 64 * PROBE
    low_pos, high_pos = ((position - 1) >> 14 << 14), ((window + 1) << 14) + 1
    for _ in range(14):
        span = max(high - low, 1)
        guess = low + int(span * (position - low_pos) / max(high_pos - low_pos, 1)) - PROBE // 3
        guess = max(low, min(guess, high - PROBE // 2))
        start, rows = lines_at(url, guess)
        if not rows:
            return None
        positions = [p for p, _ in rows]
        if positions[0] <= position <= positions[-1]:
            for p, head in rows:
                if p == position and {head[3].decode(), head[4].decode()} == set(alleles):
                    if head[6] != b"PASS":
                        return None
                    return {"ref": head[3].decode(), "alt": head[4].decode(), "pops": counts(head)}
            if positions[-1] > position or positions[0] < position:
                return None
        if positions[-1] < position:
            low, low_pos = start + 1, positions[-1]
        else:
            high, high_pos = start, positions[0]
        if high - low < 1024:
            return None
    return None


def targets(name):
    if name == "ancestry":
        out = []
        for path in sorted((ROOT / "data/ancestry-source/freqs").glob("*.json")):
            for rsid, record in json.loads(path.read_text()).items():
                alleles = sorted({a for pop in record["pops"].values() for a in pop})
                if len(alleles) == 2:
                    out.append([rsid, record["chromosome"], record["grch38"], *alleles])
        return out
    if name == "scores":
        data = json.loads((ROOT / "catalog/gwas-scores.json").read_text())
        seen = {}
        for trait in data["traits"]:
            for v in trait["variants"]:
                if v[1].isdigit():
                    seen[v[0]] = [v[0], v[1], v[3], v[4], v[5]]
        return sorted(seen.values())
    return json.loads(Path(name).read_text())


def main(name, only=None):
    wanted = targets(name)
    if only:
        keep = set(json.loads(Path(only).read_text()))
        wanted = [t for t in wanted if t[0] in keep]
    wanted.sort(key=lambda t: (int(t[1]), t[2]))
    folder = OUT / Path(name).stem
    folder.mkdir(parents=True, exist_ok=True)
    batches = [wanted[i:i + BATCH] for i in range(0, len(wanted), BATCH)]
    indexes = {}

    def run(index):
        path = folder / f"{index:05d}.json"
        if path.exists():
            return 0
        found = {}
        for rsid, chromosome, position, a, b in batches[index]:
            if chromosome not in indexes:
                indexes[chromosome] = linear_index(chromosome)
            row = find(chromosome, indexes[chromosome], position, (a, b))
            if row:
                found[rsid] = row
        path.write_text(json.dumps(found))
        return len(found)

    for chromosome in sorted({t[1] for t in wanted}, key=int):
        indexes[chromosome] = linear_index(chromosome)
    started, total = time.time(), 0
    with ThreadPoolExecutor(WORKERS) as pool:
        for i, n in enumerate(pool.map(run, range(len(batches))), 1):
            total += n
            if i % 10 == 0:
                rate = (time.time() - started) / i
                print(f"{name}: {i}/{len(batches)} batches, about {rate * (len(batches) - i) / 60:.0f} min left",
                      flush=True)
    print(f"{name}: {len(wanted)} targets, {len(batches)} batches done")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None)
