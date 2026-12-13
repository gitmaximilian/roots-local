"""Writes the plain-language texts into the catalog.

Sources:
- scripts/plain_content/traits_everyday.py, traits_health.py, traits_more.py
  and traits_types.py: titles,
  gene labels, explanations, tips and per-result headlines and meanings
  for every starter rule.
- scripts/plain_content/tips.py: recommendations that depend on the
  personal result, grouped by area.
- scripts/plain_content/scores.py: what each genetic score measures and
  what a person can do.
- scripts/plain_content/allele_frequencies.json: allele frequencies from gnomAD
  (genomes, non-Finnish Europeans) via the Ensembl REST API, used for
  "how common is your result".

German goes into catalog/starter.json and catalog/score-plain.json,
English into catalog/result-strings.json, keyed by the German text like
every other catalog string. Plain texts from earlier runs that are no
longer used are removed from the translation table.

Run from the repository root: python3 scripts/plain_language.py
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from plain_content.scores import SCORES  # noqa: E402
from plain_content.tips import TIPS  # noqa: E402
from plain_content.traits_everyday import TRAITS as EVERYDAY  # noqa: E402
from plain_content.traits_health import TRAITS as HEALTH  # noqa: E402
from plain_content.traits_more import TRAITS as MORE  # noqa: E402
from plain_content.traits_types import TRAITS as TYPES  # noqa: E402

TRAITS = {**EVERYDAY, **HEALTH, **MORE, **TYPES}
assert len(TRAITS) == len(EVERYDAY) + len(HEALTH) + len(MORE) + len(TYPES), "duplicate trait ids"

# Population whose frequencies are shown, and rules where a frequency per
# result would be misleading: TPMT *3B and *3C sit on one haplotype, and the
# three TAS2R38 markers are inherited together. G6PD and AR sit on the X
# chromosome, where the share differs between men and women.
POPULATION = "gnomADg:nfe"
NO_SHARE = {"tpmt", "bitter", "g6pd", "ar-hair-loss"}
# NAT2: the slow alleles *5, *6, *7 and *14 sit on separate haplotypes, so the
# share per result follows from the haplotype frequencies (gnomAD nfe: 0.4469,
# 0.2921, 0.0257, 0.0004; fast 0.2349) and not from independent markers.
FIXED_SHARES = {"nat2": [0.0552, 0.3594, 0.5854, None]}
UNCLEAR = "Ergebnis nicht eindeutig"

# Strings the Rust core uses, with their translations.
CORE = {
    # Bitter taste, when parents' files resolve the phase as AVI/PAV.
    "Du schmeckst Bitteres wahrscheinlich mittelstark": "You probably taste bitterness moderately",
    "Du hast je eine Kopie der empfindlichen Form PAV und der unempfindlichen Form AVI. Kohlgemüse schmeckt dir wahrscheinlich etwas bitter, aber nicht so stark wie Menschen mit zwei PAV-Kopien.":
        "You carry one copy each of the sensitive form PAV and the insensitive form AVI. Cabbage vegetables probably taste a little bitter to you, but not as strongly as to people with two PAV copies.",
    # Genetic scores: headline per range, for measurements and diseases.
    "Genetisch eher niedrigere Werte": "Genetically rather lower values",
    "Genetisch leicht unter dem Durchschnitt": "Genetically slightly below average",
    "Genetisch im Durchschnitt": "Genetically average",
    "Genetisch leicht über dem Durchschnitt": "Genetically slightly above average",
    "Genetisch eher höhere Werte": "Genetically rather higher values",
    "Genetische Veranlagung eher niedriger": "Genetic tendency rather lower",
    "Genetische Veranlagung leicht unter dem Durchschnitt": "Genetic tendency slightly below average",
    "Genetische Veranlagung im Durchschnitt": "Genetic tendency average",
    "Genetische Veranlagung leicht über dem Durchschnitt": "Genetic tendency slightly above average",
    "Genetische Veranlagung eher höher": "Genetic tendency rather higher",
    # Genetic scores: what every score can and cannot say.
    "Ein Score zählt viele kleine Erbanlagen zusammen, die in einer großen Studie mit dem Merkmal zusammenhingen. Er erklärt meist nur einen kleinen Teil der Unterschiede zwischen Menschen; Lebensstil, Umwelt und seltene Varianten fehlen. Deshalb liegen viele Menschen mit hohem Score im Alltag im Durchschnitt und umgekehrt.":
        "A score adds up many small inherited factors that were linked to the trait in a large study. It usually explains only a small part of the differences between people; lifestyle, environment and rare variants are missing. That is why many people with a high score are average in everyday life, and the other way round.",
}


def pair(value, what, tid):
    if not (isinstance(value, tuple) and len(value) == 2 and all(isinstance(v, str) and v.strip() for v in value)):
        raise SystemExit(f"{tid}: {what} must be a (de, en) pair")
    return value


def genotype_share(call, freqs):
    a, b = call[0], call[1]
    pa, pb = freqs.get(a), freqs.get(b)
    if pa is None or pb is None:
        return None
    return pa * pa if a == b else 2 * pa * pb


def outcome_share(trait, outcome, frequencies):
    """Share of people with one of the outcome's genotypes, assuming the markers are independent."""
    total = 0.0
    for key in outcome["calls"]:
        share = 1.0
        for call, marker in zip(key.split("/"), trait["markers"]):
            part = genotype_share(call, frequencies[marker][POPULATION])
            if part is None:
                return None
            share *= part
        total += share
    return round(total, 4)


def effect_shares(effect, frequencies):
    p = frequencies[effect["marker"]][POPULATION].get(effect["allele"])
    if p is None:
        return None
    return [round((1 - p) ** 2, 4), round(2 * p * (1 - p), 4), round(p * p, 4)]


def cyp_result(trait, conclusion):
    """Headline and meaning for the two-marker pharmacogenes from the copy counts."""
    a, b = [int(n) for n in re.findall(r"×(\d)", conclusion)]
    total = a + b
    if total > 2:
        return (
            UNCLEAR, "Result unclear",
            "Die Kopienzahlen passen nicht zu zwei Genkopien. Das kann an einem Lesefehler oder einer seltenen Kombination liegen. Das Ergebnis sollte im Labor überprüft werden.",
            "The copy counts do not fit two gene copies. This can be due to a reading error or a rare combination. The result should be checked in a lab.",
        )
    if trait == "cyp2c9":
        names = {(1, 0): "eine Kopie von *2", (0, 1): "eine Kopie von *3", (2, 0): "zwei Kopien von *2",
                 (1, 1): "je eine Kopie von *2 und *3", (0, 2): "zwei Kopien von *3"}
        names_en = {(1, 0): "one copy of *2", (0, 1): "one copy of *3", (2, 0): "two copies of *2",
                    (1, 1): "one copy each of *2 and *3", (0, 2): "two copies of *3"}
        if total == 0:
            return (
                "Normaler Abbau über CYP2C9", "Normal breakdown via CYP2C9",
                "Du hast keine der beiden geprüften Varianten. Dein Enzym arbeitet wahrscheinlich normal schnell, und Medikamente werden in der üblichen Dosis gegeben.",
                "You carry neither of the two variants checked. Your enzyme probably works at normal speed, and medicines are given at the usual dose.",
            )
        if total == 1 or (a, b) == (2, 0):
            return (
                "Langsamerer Abbau über CYP2C9", "Slower breakdown via CYP2C9",
                f"Du hast {names[(a, b)]}. Dein Enzym arbeitet wahrscheinlich langsamer. Manche Medikamente wie Warfarin oder Phenytoin wirken dann stärker; oft passt eine niedrigere Dosis.",
                f"You carry {names_en[(a, b)]}. Your enzyme probably works more slowly. Some medicines such as warfarin or phenytoin then act more strongly; a lower dose often suits.",
            )
        return (
            "Deutlich langsamerer Abbau über CYP2C9", "Much slower breakdown via CYP2C9",
            f"Du hast {names[(a, b)]}. Dein Enzym arbeitet wahrscheinlich deutlich langsamer. Manche Medikamente wirken dann viel stärker; die Dosis muss oft deutlich niedriger sein, oder ein anderes Mittel passt besser.",
            f"You carry {names_en[(a, b)]}. Your enzyme probably works much more slowly. Some medicines then act much more strongly; the dose often has to be clearly lower, or another medicine suits better.",
        )
    if trait == "cyp2c19":
        star2, star17 = a, b
        if (star2, star17) == (0, 0):
            return (
                "Normaler Abbau über CYP2C19", "Normal breakdown via CYP2C19",
                "Du hast keine der beiden geprüften Varianten. Dein Enzym arbeitet wahrscheinlich normal schnell.",
                "You carry neither of the two variants checked. Your enzyme probably works at normal speed.",
            )
        if (star2, star17) == (0, 1):
            return (
                "Etwas schnellerer Abbau über CYP2C19", "Slightly faster breakdown via CYP2C19",
                "Du hast eine Kopie von *17. Dein Enzym arbeitet wahrscheinlich etwas schneller. Magenschutz-Mittel wie Omeprazol wirken dann manchmal schwächer.",
                "You carry one copy of *17. Your enzyme probably works a little faster. Stomach-acid medicines such as omeprazole then sometimes work less well.",
            )
        if (star2, star17) == (0, 2):
            return (
                "Sehr schneller Abbau über CYP2C19", "Very fast breakdown via CYP2C19",
                "Du hast zwei Kopien von *17. Dein Enzym arbeitet wahrscheinlich sehr schnell. Manche Medikamente werden zu schnell abgebaut und wirken schwächer; oft passt eine höhere Dosis oder ein anderes Mittel.",
                "You carry two copies of *17. Your enzyme probably works very fast. Some medicines are broken down too quickly and work less well; a higher dose or another medicine often suits.",
            )
        if star2 == 2:
            return (
                "Kaum Abbau über CYP2C19", "Hardly any breakdown via CYP2C19",
                "Du hast zwei Kopien von *2. Dein Enzym arbeitet wahrscheinlich kaum. Clopidogrel wirkt dann oft nicht ausreichend, und manche Antidepressiva bleiben zu lange im Blut. Ärzte wählen dann meist ein anderes Mittel oder eine andere Dosis.",
                "You carry two copies of *2. Your enzyme probably hardly works. Clopidogrel then often does not work well enough, and some antidepressants stay in the blood too long. Doctors then usually choose another medicine or dose.",
            )
        return (
            "Langsamerer Abbau über CYP2C19", "Slower breakdown via CYP2C19",
            "Du hast eine Kopie von *2. Dein Enzym arbeitet wahrscheinlich langsamer. Clopidogrel wirkt dann oft schwächer.",
            "You carry one copy of *2. Your enzyme probably works more slowly. Clopidogrel then often works less well.",
        )
    if trait == "tpmt":
        if total == 0:
            return (
                "Normale TPMT-Aktivität", "Normal TPMT activity",
                "Du hast keine der beiden geprüften Varianten. Dein Enzym arbeitet wahrscheinlich normal; Thiopurine werden in der üblichen Dosis begonnen.",
                "You carry neither of the two variants checked. Your enzyme probably works normally; thiopurines are started at the usual dose.",
            )
        if (a, b) == (1, 1):
            return (
                "Verminderte TPMT-Aktivität (wahrscheinlich *3A)", "Reduced TPMT activity (probably *3A)",
                "Du trägst wahrscheinlich eine Kopie der häufigsten Variante *3A. Dein Enzym arbeitet dann langsamer; Thiopurine werden meist niedriger dosiert.",
                "You probably carry one copy of the most common variant *3A. Your enzyme then works more slowly; thiopurines are usually given at a lower dose.",
            )
        if total == 1:
            return (
                "Verminderte TPMT-Aktivität", "Reduced TPMT activity",
                "Du hast eine Kopie einer Variante. Dein Enzym arbeitet wahrscheinlich langsamer; Thiopurine werden meist niedriger dosiert.",
                "You carry one copy of a variant. Your enzyme probably works more slowly; thiopurines are usually given at a lower dose.",
            )
        return (
            "Kaum TPMT-Aktivität", "Hardly any TPMT activity",
            "Dein Enzym arbeitet wahrscheinlich kaum. Thiopurine müssen dann stark reduziert oder ersetzt werden. Das muss vor einer Behandlung im Labor bestätigt werden.",
            "Your enzyme probably hardly works. Thiopurines then have to be greatly reduced or replaced. This must be confirmed in a lab before any treatment.",
        )
    raise ValueError(trait)


def main():
    starter_path = ROOT / "catalog/starter.json"
    strings_path = ROOT / "catalog/result-strings.json"
    scores_path = ROOT / "catalog/score-plain.json"
    starter = json.loads(starter_path.read_text())
    strings = json.loads(strings_path.read_text())
    frequencies = json.loads((ROOT / "scripts/plain_content/allele_frequencies.json").read_text())
    previous_scores = json.loads(scores_path.read_text()) if scores_path.exists() else {}

    # Plain texts written by earlier runs; unused ones are dropped at the end.
    stale = set()
    for trait in starter["traits"]:
        stale.add(trait["title"])
        stale.update(v for v in (trait.get("plain") or {}).values() if isinstance(v, str))
        for outcome in trait.get("outcomes") or []:
            stale.update(filter(None, [outcome.get("plain"), outcome.get("headline")]))
        effect = trait.get("effect") or {}
        stale.update(effect.get("plain") or [])
        stale.update(effect.get("headlines") or [])
        stale.update(filter(None, effect.get("tips") or []))
        for outcome in trait.get("outcomes") or []:
            stale.update(filter(None, [outcome.get("tip")]))
    for entry in previous_scores.values():
        stale.update(entry.values())

    used = set()

    def add(de, en):
        # Texts from earlier runs may get a new translation; anything else may not change.
        if strings.get(de, en) != en and (de in used or de not in stale):
            raise SystemExit(f"Conflicting translation for: {de}")
        strings[de] = en
        used.add(de)
        return de

    for de, en in CORE.items():
        add(de, en)

    markers = {m[0]: m for m in starter["markers"]}
    seen = set()
    for trait in starter["traits"]:
        tid = trait["id"]
        entry = TRAITS.get(tid)
        if entry is None:
            raise SystemExit(f"No plain-language text for {tid}")
        seen.add(tid)
        trait["title"] = add(*pair(entry["title"], "title", tid))
        trait["gene"] = entry["gene"]
        plain = {
            "about": add(*pair(entry["about"], "about", tid)),
            "action": add(*pair(entry["action"], "action", tid)),
            "background": add(*pair(entry["background"], "background", tid)),
        }
        if entry.get("numbers"):
            plain["numbers"] = add(*pair(entry["numbers"], "numbers", tid))
        trait["plain"] = plain
        for name, url in entry.get("sources", []):
            if url not in [s[1] for s in trait["sources"]]:
                trait["sources"].append([name, url])

        if "effect" in entry and not trait.get("effect"):
            spec = entry["effect"]
            if trait["method"] != "research" or len(trait["markers"]) != 1 or trait.get("outcomes"):
                raise SystemExit(f"{tid}: a new effect allele needs a single-marker research rule without outcomes")
            marker = markers[trait["markers"][0]]
            if spec["allele"] not in marker[5]:
                raise SystemExit(f"{tid}: effect allele {spec['allele']} not among {marker[5]}")
            trait["effect"] = {
                "marker": marker[0],
                "allele": spec["allele"],
                "conclusions": [add(de, en) for de, en in entry["conclusions"]],
                "confidence": spec["confidence"],
                "clinical": spec["clinical"],
            }
        effect = trait.get("effect")
        outcomes = trait.get("outcomes") or []
        results = entry.get("results")

        if effect:
            if not results or len(results) != 3:
                raise SystemExit(f"{tid}: effect rules need three results")
            effect["headlines"] = [add(r[0], r[1]) for r in results]
            effect["plain"] = [add(r[2], r[3]) for r in results]
            effect.pop("shares", None)
            if tid not in NO_SHARE:
                shares = effect_shares(effect, frequencies)
                if shares is None:
                    raise SystemExit(f"{tid}: no frequency for effect allele {effect['allele']}")
                effect["shares"] = shares
        elif tid in ("cyp2c9", "cyp2c19", "tpmt"):
            if results:
                raise SystemExit(f"{tid}: results are generated from the copy counts")
            for outcome in outcomes:
                hd, he, md, me = cyp_result(tid, outcome["conclusion"])
                outcome["headline"] = add(hd, he)
                outcome["plain"] = add(md, me)
        elif outcomes:
            if not results or len(results) != len(outcomes):
                raise SystemExit(f"{tid}: {len(results or [])} results for {len(outcomes)} outcomes")
            for outcome, r in zip(outcomes, results):
                outcome["headline"] = add(r[0], r[1])
                outcome["plain"] = add(r[2], r[3])
        else:
            raise SystemExit(f"{tid}: no personal result")

        # Recommendations for results that call for action.
        trait.pop("area", None)
        if tid in TIPS:
            area, tips = TIPS[tid]
            trait["area"] = area
            headlines = effect["headlines"] if effect else [o["headline"] for o in outcomes]
            unknown = set(tips) - set(headlines)
            if unknown:
                raise SystemExit(f"{tid}: tips for unknown results {unknown}")
            if effect:
                effect["tips"] = [add(*tips[h]) if h in tips else None for h in headlines]
            else:
                for outcome in outcomes:
                    if outcome["headline"] in tips:
                        outcome["tip"] = add(*tips[outcome["headline"]])
                    else:
                        outcome.pop("tip", None)

        for index, outcome in enumerate(outcomes):
            outcome.pop("share", None)
            if tid in FIXED_SHARES:
                if FIXED_SHARES[tid][index] is not None:
                    outcome["share"] = FIXED_SHARES[tid][index]
                continue
            if tid in NO_SHARE or outcome["headline"] == UNCLEAR:
                continue
            share = outcome_share(trait, outcome, frequencies)
            if share is None:
                raise SystemExit(f"{tid}: no frequency for {outcome['calls']}")
            outcome["share"] = share

    if set(TIPS) - seen:
        raise SystemExit(f"Tips for unknown rules: {set(TIPS) - seen}")
    if seen != set(TRAITS):
        raise SystemExit(f"Texts for unknown rules: {set(TRAITS) - seen}")

    gwas = json.loads((ROOT / "catalog/gwas-scores.json").read_text())
    score_ids = {t["id"] for t in gwas["traits"]}
    if score_ids != set(SCORES):
        raise SystemExit(f"Score texts: missing {score_ids - set(SCORES)}, unknown {set(SCORES) - score_ids}")
    score_plain = {}
    for sid in sorted(SCORES):
        about_de, about_en, action_de, action_en = SCORES[sid]
        score_plain[sid] = {"about": add(about_de, about_en), "action": add(action_de, action_en)}

    # Drop plain texts from earlier runs that nothing uses any more.
    catalog_text = json.dumps(starter, ensure_ascii=False) + "".join(
        path.read_text() for path in sorted((ROOT / "catalog").glob("*.json"))
        if path.name not in ("starter.json", "result-strings.json", "score-plain.json")
    )
    for de in stale - used:
        if de in strings and json.dumps(de, ensure_ascii=False) not in catalog_text:
            del strings[de]

    starter_path.write_text(json.dumps(starter, ensure_ascii=False, indent=2) + "\n")
    scores_path.write_text(json.dumps(score_plain, ensure_ascii=False, indent=2) + "\n")
    strings_path.write_text(json.dumps(strings, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(seen)} rules, {len(score_plain)} scores, {len(strings)} translations")


if __name__ == "__main__":
    main()
