"""Build catalog/ancestry.json: reference allele frequencies for the ancestry estimate.

Input: data/ancestry-source/freqs/*.json from scripts/fetch_ancestry_source.py,
1000 Genomes phase 3 frequencies of all 26 populations for the SNPs of the
Illumina 660Q chip set, with GRCh37 and GRCh38 positions; and
data/gnomad-hgdp/ancestry/*.json from scripts/fetch_gnomad_hgdp.py, allele
counts of the 78 HGDP and 1000 Genomes populations in the gnomAD v3.1.2
high-coverage genomes for 61,703 candidates among those SNPs.

Sets:

- world: Africa, Europe, East Asia and South Asia (the 1000 Genomes
  populations below), the Middle East (HGDP Bedouin, Druze, Palestinian) and
  the Americas (HGDP Maya, Pima, Karitiana, Surui, Colombian), all from the
  gnomAD genomes. Each group pools the allele counts of its populations; the
  admixed populations (ACB, ASW, MXL, PUR, CLM, PEL, Mozabite) are left out.
- one regional set per world group, used only when that group dominates:
  Europe (North-West, Finland, South), Africa (far West, Nigeria, East),
  East Asia (China, Japan, mainland South-East Asia), South Asia (North-West,
  Bangladesh, South).

Markers: biallelic autosomal SNPs, not strand-symmetric (no A/T or C/G).
Within a set, markers are ranked by how well they separate its groups (the
largest frequency difference, divided by the binomial spread), at most one per
SPACING bases so neighbouring markers carry little shared information.

`calibrate` re-runs the selection on references resampled with the 1000
Genomes sample sizes, so the simulated error includes the noise of the
reference itself and the optimism of picking the most different markers. It
writes the widening factor `scale` and the typical error of every set.

Usage:
  python3 scripts/build_ancestry.py tune [sets] [counts]  # e.g. tune EUR 1000,3000
  python3 scripts/build_ancestry.py build    # write catalog/ancestry.json
  python3 scripts/build_ancestry.py calibrate [people]
Needs numpy.
"""
import json
import sys
from pathlib import Path

import numpy as np

# Apple's Accelerate matmul raises spurious floating point warnings on clean input.
np.seterr(all="ignore")

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "data/ancestry-source/freqs"
OUT = ROOT / "catalog/ancestry.json"

# 1000 Genomes phase 3 sample sizes (Ensembl /info/variation/populations).
SIZES = {
    "ACB": 96, "ASW": 61, "BEB": 86, "CDX": 93, "CEU": 99, "CHB": 103, "CHS": 105,
    "CLM": 94, "ESN": 99, "FIN": 99, "GBR": 91, "GIH": 103, "GWD": 113, "IBS": 107,
    "ITU": 102, "JPT": 104, "KHV": 99, "LWK": 99, "MSL": 85, "MXL": 64, "PEL": 85,
    "PJL": 96, "PUR": 104, "STU": 102, "TSI": 107, "YRI": 108,
}
WORLD = {
    "AFR": ["YRI", "ESN", "GWD", "MSL", "LWK"],
    "EUR": ["CEU", "GBR", "FIN", "IBS", "TSI"],
    "EAS": ["CHB", "CHS", "JPT", "CDX", "KHV"],
    "SAS": ["GIH", "PJL", "BEB", "STU", "ITU"],
}
REGIONS = {
    "EUR": {"NWE": ["CEU", "GBR"], "FIN": ["FIN"], "SEU": ["IBS", "TSI"]},
    "AFR": {"WAF": ["GWD", "MSL"], "NGA": ["YRI", "ESN"], "EAF": ["LWK"]},
    "EAS": {"CHN": ["CHB", "CHS"], "JPN": ["JPT"], "SEA": ["CDX", "KHV"]},
    "SAS": {"NWS": ["GIH", "PJL"], "BGD": ["BEB"], "SIN": ["STU", "ITU"]},
}
GNOMAD = ROOT / "data/gnomad-hgdp/ancestry"
WORLD_GNOMAD = {
    "AFR": ["yri", "esn", "gwd", "msl", "lwk"],
    "EUR": ["ceu", "gbr", "fin", "ibs", "tsi"],
    "EAS": ["chb", "chs", "jpt", "cdx", "khv"],
    "SAS": ["gih", "pjl", "beb", "stu", "itu"],
    "MID": ["bedouin", "druze", "palestinian"],
    "AMR": ["maya", "pima", "karitiana", "surui", "colombian"],
}
SPACING = 50_000
# Markers per set, from `tune`; the size of the app grows with every marker.
LIMITS = {"world": 20_000, "EUR": 10_000, "AFR": 10_000, "EAS": 10_000, "SAS": 10_000}
SYMMETRIC = {frozenset("AT"), frozenset("CG")}
# 90 % two-sided normal quantile for the range from the Fisher information.
Z90 = 1.6449
ITERATIONS = 100
TARGET = 0.9


def load():
    """Rows (rsID, chromosome, GRCh37, GRCh38, counted, other) and frequencies by population."""
    pops = sorted(SIZES)
    rows, freqs = [], []
    seen = set()
    for path in sorted(SOURCE.glob("*.json")):
        for rsid, record in json.loads(path.read_text()).items():
            if rsid in seen:
                continue
            seen.add(rsid)
            f = record["pops"]
            if not all(p in f for p in pops):
                continue
            alleles = {a for values in f.values() for a, v in values.items() if v > 0}
            if len(alleles) != 2 or not alleles <= set("ACGT") or frozenset(alleles) in SYMMETRIC:
                continue
            counted, other = sorted(alleles)
            rows.append((rsid, record["chromosome"], record["grch37"], record["grch38"], counted, other))
            freqs.append([f[p].get(counted, 0.0) for p in pops])
    return rows, pops, np.array(freqs)


def grouped(freqs, pops, groups):
    """Sample-size weighted group frequencies and the allele count behind each."""
    columns, counts = [], []
    for members in groups.values():
        idx = [pops.index(p) for p in members]
        w = np.array([SIZES[p] for p in members], float)
        columns.append(freqs[:, idx] @ w / w.sum())
        counts.append(2 * w.sum())
    return np.stack(columns, 1), np.array(counts)


def score(p):
    """Largest difference between two groups, relative to the binomial spread; -1 without data."""
    mean = p.mean(1).clip(0.02, 0.98)
    out = (p.max(1) - p.min(1)) / np.sqrt(mean * (1 - mean))
    return np.where(np.isnan(out), -1.0, out)


def pick(p, chromosomes, positions, limit):
    """Markers by rank, at most one per SPACING; for more than four groups in turns per pair of groups."""
    if p.shape[1] > 4:
        return pick_pairs(p, chromosomes, positions, limit)
    chosen, taken = [], {}
    ranked = score(p)
    for i in np.argsort(-ranked, kind="stable"):
        if ranked[i] < 0:
            break
        near = taken.setdefault(chromosomes[i], [])
        if any(abs(positions[i] - q) < SPACING for q in near):
            continue
        near.append(positions[i])
        chosen.append(i)
        if len(chosen) == limit:
            break
    return np.array(sorted(chosen))


def pick_pairs(p, chromosomes, positions, limit):
    """Each pair of groups takes its next best marker in turn, so close pairs
    such as Europe and the Middle East get as many markers as distant ones."""
    k = p.shape[1]
    valid = ~np.isnan(p).any(1)
    orders = []
    for a in range(k):
        for b in range(a + 1, k):
            mean = ((p[:, a] + p[:, b]) / 2).clip(0.02, 0.98)
            gap = np.where(valid, np.abs(p[:, a] - p[:, b]) / np.sqrt(mean * (1 - mean)), -1.0)
            orders.append(iter(np.argsort(-gap, kind="stable")))
    chosen, taken, used = [], {}, set()
    while len(chosen) < limit and orders:
        for order in list(orders):
            for i in order:
                if not valid[i]:
                    orders.remove(order)
                    break
                if i in used:
                    continue
                near = taken.setdefault(chromosomes[i], [])
                if any(abs(positions[i] - q) < SPACING for q in near):
                    continue
                near.append(positions[i])
                used.add(i)
                chosen.append(i)
                break
            else:
                orders.remove(order)
            if len(chosen) == limit:
                break
    return np.array(sorted(chosen))


def loglik(g, p, q):
    f = p @ q
    return float((g * np.log(f) + (2 - g) * np.log(1 - f)).sum())


def em(g, p, k):
    """Maximum likelihood shares on the simplex, by Newton steps on the free groups.

    Plain EM crawls when groups are similar (inside a world region it is still
    far from the optimum after hundreds of steps), so it would understate
    every regional difference. The log-likelihood is concave in the shares, so
    Newton steps with an active set reach the optimum in a few iterations.
    Mirrors `estimate` in crates/roots-core/src/ancestry.rs.
    """
    p = np.clip(p, 0.001, 0.999)
    q = np.full(k, 1.0 / k)
    free = np.ones(k, bool)
    for _ in range(ITERATIONS):
        f = p @ q
        grad = p.T @ (g / f - (2 - g) / (1 - f))
        w = g / f**2 + (2 - g) / (1 - f) ** 2
        hess = -(p * w[:, None]).T @ p
        idx = np.flatnonzero(free)
        m = len(idx)
        d = np.zeros(k)
        if m > 1:
            kkt = np.zeros((m + 1, m + 1))
            kkt[:m, :m] = hess[np.ix_(idx, idx)]
            kkt[:m, m] = kkt[m, :m] = 1
            rhs = np.append(-grad[idx], 0)
            d[idx] = np.linalg.lstsq(kkt, rhs, rcond=None)[0][:m]
        blocked = free & (q <= 0) & (d < 0)
        if blocked.any():
            free &= ~blocked
            continue
        if np.abs(d).max() < 1e-10:
            mu = grad[idx].mean()
            enter = np.flatnonzero(~free & (grad > mu + 1e-9))
            if not len(enter):
                break
            free[enter[np.argmax(grad[enter])]] = True
            continue
        neg = d < 0
        t = min(1.0, float((-q[neg] / d[neg]).min())) if neg.any() else 1.0
        base = loglik(g, p, q)
        while t > 1e-12 and loglik(g, p, q + t * d) < base - 1e-12:
            t /= 2
        q = np.maximum(q + t * d, 0)
        q[q < 1e-12] = 0
        q /= q.sum()
        free &= q > 0
        if not free.any():
            free[:] = True
    return q


def spread(g, p, q):
    """Standard error of every share from the observed Fisher information.

    The shares sum to one, so the information is taken in the first k-1
    shares and mapped back. Mirrors `spread` in crates/roots-core/src/ancestry.rs.
    """
    p = np.clip(p, 0.001, 0.999)
    k = len(q)
    f = p @ q
    w = g / f**2 + (2 - g) / (1 - f) ** 2
    info = (p * w[:, None]).T @ p
    jac = np.vstack([np.eye(k - 1), -np.ones(k - 1)])
    reduced = jac.T @ info @ jac
    try:
        cov = jac @ np.linalg.inv(reduced) @ jac.T
    except np.linalg.LinAlgError:
        return np.ones(k)
    return np.sqrt(np.clip(np.diag(cov), 0, None))


def mixtures(k, rng):
    out = [np.eye(k)[i] for i in range(k)]
    for i in range(k):
        for j in range(i + 1, k):
            for share in (0.5, 0.75):
                q = np.zeros(k)
                q[i], q[j] = share, 1 - share
                out.append(q)
    out += [rng.dirichlet(np.ones(k)) for _ in range(k)]
    return out


def simulate(p, n, chromosomes, positions, limit, people, covered, rng, bootstrap=True):
    """Simulated people; the markers are picked again on a resampled reference each round."""
    k = p.shape[1]
    shapes = mixtures(k, rng)
    cases = []
    for _ in range(max(1, people // len(shapes))):
        valid = ~np.isnan(p).any(1)
        reference = rng.binomial(n.astype(int), np.where(valid[:, None], p, 0.5)) / n
        reference[~valid] = np.nan
        idx = pick(reference, chromosomes, positions, limit)
        for q in shapes:
            # The person's own population is not the reference sample either.
            own = rng.binomial(n.astype(int), p[idx]) / n
            keep = rng.random(len(idx)) < covered
            g = rng.binomial(2, np.clip(own[keep] @ q, 0, 1)).astype(float)
            ref = reference[idx][keep]
            point = em(g, ref, k)
            low = high = point
            if bootstrap:
                se = spread(g, ref, point)
                low, high = point - Z90 * se, point + Z90 * se
            cases.append((q, point, low, high))
    return cases


def error(cases):
    return float(np.mean([np.abs(point - q).max() for q, point, _, _ in cases]))


def coverage(cases, scale):
    hits = []
    for q, point, low, high in cases:
        lo = np.maximum(point - scale * (point - low), 0)
        hi = np.minimum(point + scale * (high - point), 1)
        hits.extend((q >= lo - 1e-9) & (q <= hi + 1e-9))
    return float(np.mean(hits))


def world_gnomad(rows):
    """Group frequencies of the counted allele from the gnomAD counts, and alleles per group.

    Rows without a PASS record or with fewer than 80 % of a group's usual
    allele number get NaN and are never picked.
    """
    counts = {}
    for path in sorted(GNOMAD.glob("*.json")):
        counts.update(json.loads(path.read_text()))
    k = len(WORLD_GNOMAD)
    p = np.full((len(rows), k), np.nan)
    an = np.zeros((len(rows), k))
    for i, (rsid, _, _, _, counted, other) in enumerate(rows):
        record = counts.get(rsid)
        if not record or {record["ref"], record["alt"]} != {counted, other}:
            continue
        for j, members in enumerate(WORLD_GNOMAD.values()):
            ac = sum(record["pops"].get(m, [0, 0])[0] for m in members)
            n = sum(record["pops"].get(m, [0, 0])[1] for m in members)
            if n:
                f = ac / n
                p[i, j] = f if counted == record["alt"] else 1 - f
                an[i, j] = n
    usual = np.array([np.median(an[an[:, j] > 0, j]) for j in range(k)])
    p[(an < 0.8 * usual).any(1)] = np.nan
    return p, usual


def sets():
    rows, pops, freqs = load()
    chromosomes = np.array([r[1] for r in rows])
    positions = np.array([r[2] for r in rows])
    out = {"world": (list(WORLD_GNOMAD), *world_gnomad(rows))}
    for parent, groups in REGIONS.items():
        out[parent] = (list(groups), *grouped(freqs, pops, groups))
    return rows, chromosomes, positions, out


def tune():
    rows, chromosomes, positions, all_sets = sets()
    rng = np.random.default_rng(20261212)
    print(f"{len(rows)} usable SNPs", flush=True)
    names = [a for a in sys.argv[2:] if not a[0].isdigit()] or list(all_sets)
    limits = [int(x) for a in sys.argv[2:] if a[0].isdigit() for x in a.split(",")]
    for name in names:
        _, p, n = all_sets[name]
        for limit in limits or (2_000, 5_000, 10_000, 20_000, 40_000):
            line = []
            for covered in (0.3, 0.6, 1.0):
                cases = simulate(p, n, chromosomes, positions, limit, 30, covered, rng, bootstrap=False)
                line.append(f"{covered:.0%} read {error(cases) * 100:.1f}")
            print(f"{name} {limit}: largest error per person, points: " + ", ".join(line), flush=True)


def build():
    rows, chromosomes, positions, all_sets = sets()
    previous = json.loads(OUT.read_text()) if OUT.exists() else {}

    def entry(name, groups, p, n, old):
        idx = pick(p, chromosomes, positions, LIMITS[name])
        variants = [[rows[i][0], rows[i][1], int(rows[i][2]), int(rows[i][3]), rows[i][4], rows[i][5],
                     [round(float(x), 3) for x in p[i]]] for i in idx]
        return {"groups": groups, "scale": (old or {}).get("scale", 1.0),
                "error": (old or {}).get("error"), "variants": variants}

    out = {
        "release": "World: gnomAD v3.1.2 HGDP + 1000 Genomes genomes; regions: 1000 Genomes phase 3 "
                   "via Ensembl REST; Illumina 660Q sites, December 2026",
        **entry("world", *all_sets["world"], previous),
        "regions": {
            parent: entry(parent, *all_sets[parent], (previous.get("regions") or {}).get(parent))
            for parent in REGIONS
        },
    }
    OUT.write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"{len(rows)} usable SNPs; world {len(out['variants'])} markers; "
          + ", ".join(f"{k} {len(v['variants'])}" for k, v in out["regions"].items())
          + f"; {OUT.stat().st_size / 1e6:.1f} MB")


def calibrate():
    people = int(sys.argv[2]) if len(sys.argv) > 2 else 120
    rows, chromosomes, positions, all_sets = sets()
    data = json.loads(OUT.read_text())
    rng = np.random.default_rng(20261211)

    def one(name, target):
        _, p, n = all_sets[name]
        cases = simulate(p, n, chromosomes, positions, len(target["variants"]), people, 0.5, rng)
        raw = coverage(cases, 1.0)
        # The smallest factor, in steps of 0.05, at which the range holds the
        # true share in at least 90 % of cases; it may also narrow the range.
        scale = 0.3
        while coverage(cases, scale) < TARGET and scale < 8:
            scale = round(scale + 0.05, 2)
        target["scale"], target["error"] = scale, round(error(cases), 3)
        print(f"{name}: {len(cases)} simulated people, {len(target['variants'])} markers, half read; "
              f"largest error per person {error(cases) * 100:.1f} points on average; Fisher range "
              f"covers {raw:.0%}, with scale {scale} {coverage(cases, scale):.0%}", flush=True)

    one("world", data)
    for parent, target in data["regions"].items():
        one(parent, target)
    OUT.write_text(json.dumps(data, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    step = sys.argv[1] if len(sys.argv) > 1 else ""
    {"tune": tune, "build": build, "calibrate": calibrate}.get(step, lambda: sys.exit(__doc__))()
