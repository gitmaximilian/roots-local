import { useMemo, useState } from "react";
import { Search } from "lucide-react";
import { resultText, t, formatNumber } from "./locale";
import { areaOf, areas, ResultList, type AreaId } from "./life";
import { isMedical } from "./finding-ui";
import type { Finding, MedicineEntry } from "./types";

/** A result stands out when it calls for a step, is rare, or lies far from the middle. */
export function standsOut(f: Finding) {
  if (f.status !== "personal" || !f.conclusion) return false;
  if (f.tip) return true;
  if (f.share != null && f.share < 0.15) return true;
  const p = f.score?.percentile;
  return p != null && (p < 10 || p > 90);
}

/** Search all results by topic, gene or medicine, narrowed by area or to what stands out. */
export function Finder({
  findings,
  medicines,
  showMedical,
  inspected,
  onOpen,
}: {
  findings: Finding[];
  medicines: MedicineEntry[];
  showMedical: boolean;
  inspected?: string;
  onOpen: (finding: Finding) => void;
}) {
  const [query, setQuery] = useState("");
  const [area, setArea] = useState<AreaId>();
  const [notable, setNotable] = useState(false);
  const base = findings.filter((f) => f.status === "personal" && f.conclusion && (showMedical || !isMedical(f)));
  const present = new Set(base.map(areaOf));
  const matches = useMemo(() => {
    const q = query.trim().toLowerCase();
    const byDrug = new Set(
      q
        ? medicines
            .filter((m) => m.drugs.some(([de, en]) => de.toLowerCase().includes(q) || en.toLowerCase().includes(q)))
            .map((m) => m.id)
        : [],
    );
    return base.filter((f) => {
      if (area && areaOf(f) !== area) return false;
      if (notable && !standsOut(f)) return false;
      if (!q) return true;
      if (byDrug.has(f.id)) return true;
      return [f.title, resultText(f.title), f.headline ?? "", resultText(f.headline ?? ""), f.gene ?? "", ...f.checks.flatMap((c) => [c.gene, c.id])]
        .some((v) => v.toLowerCase().includes(q));
    });
  }, [base, query, area, notable, medicines]);
  const idle = !query.trim() && !area && !notable;
  return (
    <section className="finder" aria-labelledby="finder-heading" data-idle={idle ? "" : undefined}>
      <header className="section-heading">
        <h2 id="finder-heading">{t("Alle Ergebnisse durchsuchen")}</h2>
      </header>
      <div className="finder-controls">
        <label className="search">
          <Search size={16} aria-hidden="true" />
          <input
            type="search"
            aria-label={t("Thema, Gen oder Medikament")}
            placeholder={t("Thema, Gen oder Medikament")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </label>
        <div className="chips" role="group" aria-label={t("Filter")}>
          <button className="chip" aria-pressed={notable} onClick={() => setNotable(!notable)}>
            {t("Nur Auffälliges")}
          </button>
          {areas()
            .filter((a) => present.has(a.id))
            .map((a) => (
              <button key={a.id} className="chip" data-area={a.id} aria-pressed={area === a.id}
                onClick={() => setArea(area === a.id ? undefined : a.id)}>
                <a.Icon size={14} aria-hidden="true" />
                {a.label}
              </button>
            ))}
        </div>
      </div>
      <p className="muted finder-count" role="status">
        {formatNumber(matches.length)} {matches.length === 1 ? t("Ergebnis") : t("Ergebnisse")}
      </p>
      {matches.length > 0 ? (
        // Without a query or filter a short preview; "show all" opens the rest.
        <ResultList key={`${query}|${area}|${notable}`} findings={matches} showMedical={showMedical}
          inspected={inspected} grouped={!area && !idle} limit={idle ? 4 : 8} onOpen={onOpen} />
      ) : (
        <p>{t("Keine passenden Ergebnisse. Versuche ein anderes Wort oder entferne einen Filter.")}</p>
      )}
    </section>
  );
}
