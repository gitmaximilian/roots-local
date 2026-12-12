"""Refresh the synthetic ancestry rows of fixtures/synthetic-myheritage.txt.

The example person is synthetic: 90 % European (North-West Europe) and 10 %
South Asian ancestry. Their genotypes at WORLD reference markers and at
markers of the European regional set are drawn from those frequencies with a fixed seed, so the
example shows the estimate, its range, and the split within Europe.

Rows of the fixture that are not ancestry markers stay as they are; earlier
ancestry rows (marked by the comment below the header) are replaced.

Usage: python3 scripts/make_ancestry_fixture.py
"""
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "fixtures/synthetic-myheritage.txt"
WORLD, EUROPE = 1500, 2500
MIX = {"EUR": 0.9, "SAS": 0.1}


def main():
    data = json.loads((ROOT / "catalog/ancestry.json").read_text())
    starter = json.loads((ROOT / "catalog/starter.json").read_text())
    rule_ids = {m[0] for m in starter["markers"]}
    lines = FIXTURE.read_text().splitlines()
    header = [l for l in lines if l.startswith("#") or l.startswith("RSID")]
    rows = [l for l in lines if l and not l.startswith("#") and not l.startswith("RSID")]
    # Rule rows and the no-call row stay; the rest is synthetic ancestry data.
    kept = [r for r in rows if r.split(",")[0] in rule_ids or r.endswith(",--")]
    taken = {(r.split(",")[1], int(r.split(",")[2])) for r in kept}
    # Catalog rule positions never become ancestry rows, so the rule results stay as they are.
    taken |= {(m[2], m[3]) for m in starter["markers"]} | {(m[2], m[4]) for m in starter["markers"]}
    rng = random.Random(20261211)
    groups = data["groups"]

    def call(v, p):
        copies = sum(rng.random() < p for _ in range(2))
        return f"{v[0]},{v[1]},{v[2]},{v[4] * copies}{v[5] * (2 - copies)}"

    new = []
    for v in rng.sample(data["variants"], WORLD):
        if (v[1], v[2]) in taken or v[0] in rule_ids:
            continue
        taken.add((v[1], v[2]))
        p = sum(share * v[6][groups.index(g)] for g, share in MIX.items())
        new.append(call(v, p))
    europe = data["regions"]["EUR"]
    nwe = europe["groups"].index("NWE")
    candidates = [v for v in europe["variants"] if (v[1], v[2]) not in taken and v[0] not in rule_ids]
    for v in rng.sample(candidates, EUROPE):
        taken.add((v[1], v[2]))
        new.append(call(v, v[6][nwe]))
    # The rule rows keep their order; the ancestry rows follow by position.
    body = kept + sorted(new, key=lambda r: (int(r.split(",")[1]), int(r.split(",")[2])))
    FIXTURE.write_text("\n".join(header + body) + "\n")
    print(f"{len(kept)} rule rows, {len(new)} ancestry rows")


if __name__ == "__main__":
    main()
