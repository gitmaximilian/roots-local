import { formatNumber, t } from "./locale";
import type { Lineage, Lineages } from "./types";

const percent = (value: number) => `${formatNumber(Math.round(value * 100))} %`;

/** The way from the oldest shown group down to the haplogroup, as a line of steps. */
function Path({ lineage }: { lineage: Lineage }) {
  return (
    <ol className="lineage-path" aria-label={t("Weg im Stammbaum")}>
      {lineage.path.map((name) => (
        <li key={name}>{name}</li>
      ))}
      <li aria-current="true">{lineage.haplogroup}</li>
    </ol>
  );
}

function Maternal({ lineages, compact }: { lineages: Lineages; compact?: boolean }) {
  const lineage = lineages.maternal;
  return (
    <div className="lineage" data-line="maternal">
      <h3>{t("Mutterlinie")}</h3>
      {lineage ? (
        <>
          <p className="lineage-name">{lineage.haplogroup}</p>
          {!compact && <Path lineage={lineage} />}
          <p>
            {t("Übereinstimmung mit dem Stammbaum {q}, aus {n} gelesenen Stellen.")
              .replace("{q}", percent(lineage.quality))
              .replace("{n}", formatNumber(lineage.tested))}
            {lineage.quality < 0.8 && " " + t("Unsicher: Deine Datei passt zu keinem Zweig gut.")}
          </p>
        </>
      ) : (
        <p>
          {lineages.mt_calls > 0
            ? t("Deine Datei enthält zu wenige Stellen der Mitochondrien-DNA.")
            : t("Deine Datei enthält keine Mitochondrien-DNA.")}
        </p>
      )}
    </div>
  );
}

function Paternal({ lineages, compact }: { lineages: Lineages; compact?: boolean }) {
  const lineage = lineages.paternal;
  return (
    <div className="lineage" data-line="paternal">
      <h3>{t("Vaterlinie")}</h3>
      {lineage ? (
        <>
          <p className="lineage-name">{lineage.haplogroup}</p>
          {!compact && <Path lineage={lineage} />}
          <p>
            {t("{f} von {n} geprüften Stellen auf dem Weg dorthin passen.")
              .replace("{f}", formatNumber(lineage.found))
              .replace("{n}", formatNumber(lineage.expected))}
          </p>
        </>
      ) : (
        <p>
          {lineages.pattern === "xx"
            ? t("Frauen haben kein Y-Chromosom. Die Vaterlinie lässt sich über einen männlichen Verwandten bestimmen, etwa Vater oder Bruder.")
            : lineages.y_calls > 0
              ? t("Deine Datei enthält zu wenige Stellen des Y-Chromosoms.")
              : t("Deine Datei enthält kein Y-Chromosom.")}
        </p>
      )}
    </div>
  );
}

/** Maternal and paternal haplogroup side by side, with what they mean;
 * `compact` for the overview leaves out the paths, the background and the sources. */
export function LineagePanel({ lineages, compact }: { lineages: Lineages; compact?: boolean }) {
  if (!lineages.maternal && !lineages.paternal && !lineages.mt_calls && !lineages.y_calls) return null;
  return (
    <section className="lineage-panel" aria-labelledby="lineage-heading" data-area="origins" data-compact={compact ? "" : undefined}>
      <h2 id="lineage-heading">{t("Mutter- und Vaterlinie")}</h2>
      <div className="lineage-grid">
        <Maternal lineages={lineages} compact={compact} />
        <Paternal lineages={lineages} compact={compact} />
      </div>
      {!compact && <><p className="muted">
        {t("Die Mitochondrien-DNA erbst du nur von deiner Mutter, das Y-Chromosom nur ein Sohn von seinem Vater. Eine Haplogruppe ist der Zweig dieser einen Linie im Stammbaum der Menschheit. Sie beschreibt nur eine von vielen Tausend Ahnenlinien und sagt nichts über Aussehen, Gesundheit oder Volkszugehörigkeit.")}
      </p>
      <p className="muted lineage-source">
        {[lineages.maternal?.release ?? "PhyloTree Build 17", lineages.paternal?.release]
          .filter(Boolean)
          .join(" · ")}
      </p></>}
    </section>
  );
}
