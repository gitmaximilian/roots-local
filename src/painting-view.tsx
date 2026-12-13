import { formatNumber, t } from "./locale";
import { regionNames } from "./ancestry-view";
import type { Painting } from "./types";

const percent = (value: number) => `${formatNumber(Math.round(value * 100))} %`;

/** Each autosome as two stripes, one per copy, coloured by world region. */
export function PaintingPanel({ painting }: { painting: Painting }) {
  const longest = Math.max(...painting.lengths.map(([, length]) => length));
  return (
    <section className="painting-panel" aria-labelledby="painting-heading" data-area="origins">
      <h2 id="painting-heading">{t("Herkunft entlang deiner Chromosomen")}</h2>
      <p className="muted">
        {t("Für jeden Abschnitt schätzt das Modell, aus welcher Weltregion die beiden Kopien stammen. Welche Kopie von welchem Elternteil kommt, lässt sich ohne die Eltern nicht sagen; oben und unten sind deshalb beliebig. Europa, Naher Osten und Südasien sind sich zu ähnlich, um sie hier zu trennen, und teilen eine Farbe.")}
      </p>
      <ul className="painting-legend" aria-label={t("Anteil am Genom")}>
        {painting.shares.map(([id, share]) => (
          <li key={id} data-region={id}>
            <span className="swatch" aria-hidden="true" />
            {regionNames()[id] ?? id} <b className="num">{percent(share)}</b>
          </li>
        ))}
      </ul>
      <ol className="painting-chromosomes">
        {painting.lengths.map(([name, length]) => {
          const segments = painting.segments.filter((s) => s.chromosome === name);
          const label = segments
            .map((s) => `${formatNumber(Math.round(s.start / 1e6))}–${formatNumber(Math.round(s.end / 1e6))} Mb: ${regionNames()[s.first] ?? s.first} / ${regionNames()[s.second] ?? s.second}`)
            .join("; ");
          return (
            <li key={name}>
              <span className="painting-name">{name}</span>
              <svg viewBox={`0 0 ${length / 1e5} 10`} preserveAspectRatio="none" style={{ width: `${(length / longest) * 100}%` }}
                role="img" aria-label={`${t("Chromosom")} ${name}: ${label}`}>
                {segments.flatMap((s) => [
                  <rect key={`${s.start}a`} className={`band ${s.first}`} x={s.start / 1e5} y={0} width={(s.end - s.start) / 1e5} height={4.6}
                    opacity={s.certainty < 0.6 ? 0.45 : 1} />,
                  <rect key={`${s.start}b`} className={`band ${s.second}`} x={s.start / 1e5} y={5.4} width={(s.end - s.start) / 1e5} height={4.6}
                    opacity={s.certainty < 0.6 ? 0.45 : 1} />,
                ])}
              </svg>
            </li>
          );
        })}
      </ol>
      <p className="muted">
        {t("Aus {n} Stellen deiner Datei. In Simulationen gemischter Herkunft stimmte die Zuordnung an mindestens {a} der Stellen. Blasse Abschnitte sind unsicher; kurze Abschnitte einer seltenen Region können Messrauschen sein.")
          .replace("{n}", formatNumber(painting.markers))
          .replace("{a}", percent(painting.accuracy))}
      </p>
    </section>
  );
}
