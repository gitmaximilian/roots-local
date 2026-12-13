import { formatNumber, t } from "./locale";
import { WORLD } from "./world-dots";
import type { AncestryRegion, AncestryView } from "./types";

const CODE: Record<string, string> = { a: "AFR", e: "EUR", o: "EAS", s: "SAS", m: "MID", n: "AMR" };

export const regionNames = (): Record<string, string> => ({
  AFR: t("Afrika"),
  EUR: t("Europa"),
  EAS: t("Ostasien"),
  SAS: t("Südasien"),
  MID: t("Naher Osten und Nordafrika"),
  AMR: t("Amerika (indigen)"),
  WEA: t("Europa, Naher Osten und Südasien"),
  NWE: t("Nord- und Westeuropa"),
  FIN: t("Finnland"),
  SEU: t("Südeuropa"),
  WAF: t("Westafrika (Gambia, Sierra Leone)"),
  NGA: t("Nigeria"),
  EAF: t("Ostafrika (Kenia)"),
  CHN: t("China"),
  JPN: t("Japan"),
  SEA: t("Südostasien (Vietnam, Südchina)"),
  NWS: t("Pakistan und Nordwestindien"),
  BGD: t("Bangladesch"),
  SIN: t("Südindien und Sri Lanka"),
});

const within = (): Record<string, string> => ({
  AFR: t("Innerhalb Afrikas"),
  EUR: t("Innerhalb Europas"),
  EAS: t("Innerhalb Ostasiens"),
  SAS: t("Innerhalb Südasiens"),
});

/** "In simulations the estimate was off by about n points" for an error from 0 to 1. */
const typicalError = (error?: number | null) =>
  error == null ? "" : " " + t("In Simulationen lag die Schätzung im Mittel um {n} Prozentpunkte daneben.").replace("{n}", formatNumber(Math.max(1, Math.round(error * 100))));

const percent = (value: number) => `${formatNumber(Math.round(value * 100))} %`;

/** Land as dots; each reference region is filled as strongly as its share. */
export function WorldMap({ regions }: { regions: AncestryRegion[] }) {
  const share = new Map(regions.map((r) => [r.id, r.share]));
  const cols = WORLD[0].length;
  return (
    <svg className="world-map" viewBox={`0 0 ${cols * 6} ${WORLD.length * 6}`} role="img"
      aria-label={regions.map((r) => `${regionNames()[r.id]} ${percent(r.share)}`).join(", ")}>
      {WORLD.flatMap((row, y) =>
        [...row].map((cell, x) => {
          if (cell === ".") return null;
          const id = CODE[cell];
          const value = id ? share.get(id) ?? 0 : 0;
          return (
            <circle key={`${x}-${y}`} cx={x * 6 + 3} cy={y * 6 + 3} r={2.1}
              className={id ? `dot ${id}` : "dot other"}
              style={id ? { opacity: value < 0.01 ? 0.16 : 0.3 + 0.7 * Math.sqrt(value) } : undefined} />
          );
        }),
      )}
    </svg>
  );
}

/** Shares as bars on one scale, the 90 % range as a line across each bar. */
export function ShareBars({ regions, label }: { regions: AncestryRegion[]; label: string }) {
  const sorted = [...regions].sort((a, b) => b.share - a.share);
  return (
    <ul className="share-bars" aria-label={label}>
      {sorted.map((r) => (
        <li key={r.id} data-region={r.id}>
          <span className="share-name">{regionNames()[r.id] ?? r.id}</span>
          <span className="share-track" aria-hidden="true">
            <span className="share-fill" style={{ width: `${r.share * 100}%` }} />
            <span className="share-range" style={{ left: `${r.low * 100}%`, width: `${Math.max(0.6, (r.high - r.low) * 100)}%` }} />
          </span>
          <span className="share-value">
            <b className="num">{percent(r.share)}</b>
            {percent(r.low) !== percent(r.high) && <small>{percent(r.low)}–{percent(r.high)}</small>}
          </span>
        </li>
      ))}
    </ul>
  );
}

export function AncestryPanel({ view, onOpen }: { view: AncestryView; onOpen?: () => void }) {
  const top = [...view.regions].sort((a, b) => b.share - a.share)[0];
  return (
    <section className="ancestry-panel" aria-labelledby="ancestry-heading" data-area="origins" data-split={view.detail?.regions.length ? "" : undefined}>
      <div className="ancestry-copy">
        <h2 id="ancestry-heading">{t("Woher deine Vorfahren stammen")}</h2>
        <p className="ancestry-lead">
          {top.share >= 0.7
            ? t("Vor allem aus {r}.").replace("{r}", regionNames()[top.id])
            : t("Aus mehreren Weltregionen.")}
        </p>
        <ShareBars regions={view.regions} label={t("Anteile nach Weltregion")} />
        {view.detail && view.detail.regions.length > 0 && (
          <div className="region-split" data-parent={view.detail.parent}>
            <h3>{within()[view.detail.parent] ?? view.detail.parent}</h3>
            <ShareBars regions={view.detail.regions} label={within()[view.detail.parent] ?? view.detail.parent} />
            <p className="muted">
              {t("Nur ein Hinweis: Die Teile einer Weltregion unterscheiden sich genetisch wenig.")}
              {typicalError(view.detail.error)}
            </p>
          </div>
        )}
        <p className="muted">
          {t("Geschätzt aus {n} Stellen deiner Datei. Die Linie zeigt den Bereich, der in Simulationen den wahren Anteil in 9 von 10 Fällen enthält.").replace("{n}", formatNumber(view.markers))}
          {typicalError(view.error)}
        </p>
        {onOpen && (
          <button className="text-button ancestry-details" onClick={onOpen}>{t("Methode und Grenzen")}</button>
        )}
      </div>
      <WorldMap regions={view.regions} />
    </section>
  );
}
