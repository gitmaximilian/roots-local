"""Calibrate the ancestry range: how much must the bootstrap range widen to
hold the true share nine times in ten?

The bootstrap in crates/roots-core/src/ancestry.rs only sees which markers a
file has. It does not see that the reference frequencies are themselves
estimates from a few hundred people. This script simulates people whose true
frequencies differ from the reference by that sampling noise, reads only a
part of the markers (as a chip would), runs the same EM and bootstrap, and
finds the factor by which the range must be widened so that it covers the
true share in at least 90 % of cases. It writes that factor into
catalog/ancestry.json as "scale" and prints the typical error.

Usage: python3 scripts/calibrate_ancestry.py [trials]
Needs numpy.
"""
import json
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "catalog/ancestry.json"
# People per reference group in 1000 Genomes phase 3.
SIZES = {"AFR": 661, "EUR": 503, "EAS": 504, "SAS": 489, "NWE": 190, "FIN": 99, "SEU": 214}
BOOTSTRAP = 40
ITERATIONS = 300
COVERED = 0.5  # share of reference markers a chip reads
TARGET = 0.9


def em(g, p, k):
    p = np.clip(p, 0.001, 0.999)
    q = np.full(k, 1.0 / k)
    for _ in range(ITERATIONS):
        a = p * q
        a /= a.sum(1, keepdims=True)
        b = (1 - p) * q
        b /= b.sum(1, keepdims=True)
        new = (g[:, None] * a + (2 - g)[:, None] * b).sum(0) / (2 * len(g))
        if np.abs(new - q).sum() < 1e-7:
            return new
        q = new
    return q


def mixtures(k, rng):
    """Single groups, two-way and three-way mixtures, and random ones."""
    out = [np.eye(k)[i] for i in range(k)]
    for i in range(k):
        for j in range(i + 1, k):
            for share in (0.5, 0.75, 0.9):
                q = np.zeros(k)
                q[i], q[j] = share, 1 - share
                out.append(q)
    out += [rng.dirichlet(np.ones(k)) for _ in range(k * 2)]
    return out


def simulate(set_, groups, trials, rng):
    p = np.array([v[6] for v in set_["variants"]])
    n = np.array([2 * SIZES[g] for g in groups])
    k = len(groups)
    cases = []
    for q in mixtures(k, rng):
        for _ in range(max(1, trials // (k * 6))):
            true = rng.binomial(n, p) / n  # the people's own frequencies
            keep = rng.random(len(p)) < COVERED
            with np.errstate(all="ignore"):
                mix = true[keep] @ q
            g = rng.binomial(2, np.clip(mix, 0, 1)).astype(float)
            ref = p[keep]
            point = em(g, ref, k)
            samples = np.array([
                em(g[idx], ref[idx], k)
                for idx in (rng.integers(0, len(g), len(g)) for _ in range(BOOTSTRAP))
            ])
            low = np.minimum(np.sort(samples, 0)[int(BOOTSTRAP * 0.05)], point)
            high = np.maximum(np.sort(samples, 0)[min(int(BOOTSTRAP * 0.95), BOOTSTRAP - 1)], point)
            cases.append((q, point, low, high))
    return cases


def coverage(cases, scale):
    hits = []
    for q, point, low, high in cases:
        lo = np.maximum(point - scale * (point - low), 0)
        hi = np.minimum(point + scale * (high - point), 1)
        hits.extend((q >= lo - 1e-9) & (q <= hi + 1e-9))
    return float(np.mean(hits))


def calibrate(set_, groups, trials, rng, label):
    cases = simulate(set_, groups, trials, rng)
    error = np.mean([np.abs(point - q).max() for q, point, _, _ in cases])
    raw = coverage(cases, 1.0)
    scale = 1.0
    while coverage(cases, scale) < TARGET and scale < 6:
        scale = round(scale + 0.1, 2)
    print(f"{label}: {len(cases)} simulated people, {len(set_['variants'])} markers, "
          f"{COVERED:.0%} read; largest error per person {error * 100:.1f} points on average; "
          f"bootstrap range covers {raw:.0%}, with scale {scale} {coverage(cases, scale):.0%}")
    return scale


def main():
    trials = int(sys.argv[1]) if len(sys.argv) > 1 else 240
    rng = np.random.default_rng(20261211)
    data = json.loads(DATA.read_text())
    data["scale"] = calibrate(data, data["groups"], trials, rng, "world")
    if data.get("europe"):
        data["europe"]["scale"] = calibrate(data["europe"], data["europe"]["groups"], trials, rng, "europe")
    DATA.write_text(json.dumps(data, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    main()
