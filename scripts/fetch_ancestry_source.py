"""Download the source data for catalog/ancestry.json from the Ensembl REST API.

Three steps, each resumable: finished parts are kept on disk and skipped when
the script runs again.

  sites   SNPs of the Illumina 660Q chip set on GRCh37, chromosome 1 to 22, in
          windows of 5 Mb (GET /overlap/region, variant_set=Illumina_660Q).
          Most consumer chips read a large part of these positions.
  freqs   1000 Genomes phase 3 frequencies of all 26 populations and the
          GRCh38 position for those SNPs, 200 per request (POST
          /variation/homo_sapiens?pops=1 on the current server). One request
          takes about a minute, so this step runs for hours.

Output goes to data/ancestry-source/ (ignored by git).

Usage:
  python3 scripts/fetch_ancestry_source.py sites
  python3 scripts/fetch_ancestry_source.py freqs
"""
import json
import sys
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data/ancestry-source"
GRCH37 = "https://grch37.rest.ensembl.org"
GRCH38 = "https://rest.ensembl.org"
CHIP = "Illumina_660Q"
WINDOW = 2_000_000
BATCH = 200
WORKERS = 4
FREQ_WORKERS = 10
# GRCh37 chromosome lengths.
LENGTHS = [249250621, 243199373, 198022430, 191154276, 180915260, 171115067, 159138663,
           146364022, 141213431, 135534747, 135006516, 133851895, 115169878, 107349540,
           102531392, 90354753, 81195210, 78077248, 59128983, 63025520, 48129895, 51304566]
SYMMETRIC = {frozenset("AT"), frozenset("CG")}


def request(url, body=None):
    data = json.dumps(body).encode() if body is not None else None
    headers = {"Content-Type": "application/json", "Accept": "application/json"}
    for attempt in range(8):
        try:
            req = urllib.request.Request(url, data=data, headers=headers)
            with urllib.request.urlopen(req, timeout=400) as response:
                return json.loads(response.read())
        except urllib.error.HTTPError as error:
            if error.code == 400:
                return {}
            wait = float(error.headers.get("Retry-After") or 0) or 5 * (attempt + 1)
        except (urllib.error.URLError, TimeoutError, ConnectionError, json.JSONDecodeError):
            wait = 5 * (attempt + 1)
        time.sleep(wait)
    raise RuntimeError(f"no answer from {url}")


def sites():
    folder = OUT / "sites"
    folder.mkdir(parents=True, exist_ok=True)
    jobs = [(c, s) for c, length in enumerate(LENGTHS, 1) for s in range(1, length + 1, WINDOW)]

    def run(job):
        chromosome, start = job
        path = folder / f"{chromosome}_{start}.json"
        if path.exists():
            return 0
        end = min(start + WINDOW - 1, LENGTHS[chromosome - 1])
        url = (f"{GRCH37}/overlap/region/human/{chromosome}:{start}-{end}"
               f"?feature=variation;variant_set={CHIP};content-type=application/json")
        found = []
        for v in request(url) or []:
            alleles = v.get("alleles") or []
            if (v.get("id", "").startswith("rs") and len(alleles) == 2
                    and all(a in "ACGT" and len(a) == 1 for a in alleles)
                    and frozenset(alleles) not in SYMMETRIC):
                found.append([v["id"], str(chromosome), v["start"]])
        path.write_text(json.dumps(found))
        return len(found)

    with ThreadPoolExecutor(WORKERS) as pool:
        done = 0
        for i, n in enumerate(pool.map(run, jobs), 1):
            done += n
            if i % 50 == 0:
                print(f"sites {i}/{len(jobs)} windows", flush=True)
    total = sum(len(json.loads(p.read_text())) for p in folder.glob("*.json"))
    print(f"sites: {total} SNPs in {len(jobs)} windows")


def all_sites():
    out = {}
    for path in sorted((OUT / "sites").glob("*.json")):
        for rsid, chromosome, position in json.loads(path.read_text()):
            out[rsid] = (chromosome, position)
    return out


def freqs():
    folder = OUT / "freqs"
    folder.mkdir(parents=True, exist_ok=True)
    where = all_sites()
    ids = sorted(where)
    batches = [ids[i:i + BATCH] for i in range(0, len(ids), BATCH)]

    def run(index):
        path = folder / f"{index:05d}.json"
        if path.exists():
            return
        answer = request(f"{GRCH38}/variation/homo_sapiens?pops=1", {"ids": batches[index]})
        kept = {}
        for rsid, record in (answer or {}).items():
            pops = {}
            for p in record.get("populations", []):
                name = p.get("population", "")
                if name.startswith("1000GENOMES:phase_3:"):
                    pops.setdefault(name.split(":")[-1], {})[p["allele"]] = p["frequency"]
            new = [m for m in record.get("mappings", [])
                   if m.get("assembly_name") == "GRCh38" and m.get("seq_region_name", "").isdigit()]
            name = record.get("name", rsid)
            if pops and len(new) == 1 and name in where and new[0]["seq_region_name"] == where[name][0]:
                kept[name] = {
                    "chromosome": where[name][0],
                    "grch37": where[name][1],
                    "grch38": new[0]["start"],
                    "pops": pops,
                }
        path.write_text(json.dumps(kept))

    started = time.time()
    with ThreadPoolExecutor(FREQ_WORKERS) as pool:
        for i, _ in enumerate(pool.map(run, range(len(batches))), 1):
            if i % 20 == 0:
                rate = (time.time() - started) / i
                print(f"freqs {i}/{len(batches)} batches, about {rate * (len(batches) - i) / 60:.0f} min left",
                      flush=True)
    print(f"freqs: {len(batches)} batches done")


if __name__ == "__main__":
    step = sys.argv[1] if len(sys.argv) > 1 else ""
    if step == "sites":
        sites()
    elif step == "freqs":
        freqs()
    else:
        sys.exit(__doc__)
