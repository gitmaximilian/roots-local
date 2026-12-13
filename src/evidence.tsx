import { formatNumber, t } from "./locale";
import type { Finding } from "./types";
import scaleJson from "../catalog/evidence-scale.json";

/** The one evidence scale, shared with the PDF: evidence text to step. */
const scale: Record<string, number> = scaleJson;

/** How a result is backed, from a treatment guideline (3) to a single study (0). */
export function evidenceTier(f: Finding): number | null {
  if (f.method === "genome") return null;
  if (f.score || f.study) return 0;
  const e = f.evidence;
  if (e in scale) return scale[e];
  // Texts from catalogs loaded later, which the scale does not list yet.
  if (/Leitlinie|Gen-Wirkstoff/.test(e)) return 3;
  if (/Klinisch|Risikofaktor|Gut untersucht|Funktionelle Variante/.test(e)) return 2;
  if (/Repliziert|Genomweit|Pigmentierung|Kombination|Bevölkerungsgenetik/.test(e)) return 1;
  return 0;
}

const steps = () => [
  { label: t("Eine Studie"), text: t("Ein Zusammenhang aus einzelnen Studien oder dem Labor.") },
  { label: t("Mehrere Studien"), text: t("Mehrere große Studien fanden denselben Zusammenhang.") },
  { label: t("Klinisch belegt"), text: t("Die Variante ist in der Medizin gut untersucht.") },
  { label: t("Leitlinie"), text: t("Eine ärztliche Leitlinie (CPIC oder DPWG) nennt diese Variante.") },
];

/** The four levels of evidence, with this result's level marked, and how much of it the chip read. */
export function EvidenceLadder({ finding }: { finding: Finding }) {
  const tier = evidenceTier(finding);
  if (tier === null) return null;
  const read = finding.checks.filter((c) => c.call).length;
  const all = finding.checks.length;
  return (
    <section className="evidence-ladder" aria-label={t("Wie gut das belegt ist")}>
      <h3>{t("Wie gut das belegt ist")}</h3>
      <ol>
        {steps().map((step, i) => (
          <li key={step.label} className={i === tier ? "on" : i < tier ? "below" : ""}
            aria-current={i === tier ? "true" : undefined}>
            <span>{step.label}</span>
          </li>
        ))}
      </ol>
      <p>{steps()[tier].text}</p>
      {all > 0 && !finding.score && (
        <p className="muted">
          {read === all
            ? t("Alle nötigen Stellen wurden in deiner Datei gemessen.")
            : read === 0
              ? t("Keine der nötigen Stellen ist in deiner Datei.")
              : `${formatNumber(read)} ${t("von")} ${formatNumber(all)} ${t("nötigen Stellen wurden in deiner Datei gemessen.")}`}
        </p>
      )}
    </section>
  );
}
