import { useId, useRef, useState, type ReactNode } from "react";
import { ArrowRight, ExternalLink, X } from "lucide-react";
import { formatNumber, resultText, t } from "./locale";
import type { Confidence, Finding, MarkerCheck, Status } from "./types";
import { usePanelFocus } from "./panel-focus";

export const statusLabels = () => ({
  personal: t("Ergebnis"),
  research: t("Nur Studienhinweis"),
  missing: t("Ohne Ergebnis"),
});

/** Short explanations for terms people meet for the first time. */
const terms = () => ({
  gene: t("Ein Abschnitt der DNA mit der Bauanleitung für ein Eiweiß, etwa ein Enzym. Jeder Mensch hat rund 20.000 Gene."),
  variant: t("Eine Stelle, an der sich Menschen in ihrer DNA unterscheiden. Die meisten Varianten sind häufig und harmlos."),
  copies: t("Du hast jedes Gen zweimal, eine Kopie von der Mutter und eine vom Vater. Deshalb kannst du eine Variante null-, ein- oder zweimal haben."),
  genotype: t("Die zwei Buchstaben an einer Stelle deiner DNA, je einer von jedem Elternteil."),
  locus: t("Eine Stelle im Genom, die in einer Studie mit dem Merkmal zusammenhing."),
  score: t("Ein Score zählt viele kleine Erbanlagen zusammen. Jede einzelne wirkt winzig, zusammen zeigen sie eine grobe Tendenz."),
  percentile: t("Wie viel Prozent der Studienpopulation einen niedrigeren Score haben."),
  relative: t("Um wie viel ein Risiko steigt, verglichen mit Menschen ohne die Variante. 2-fach heißt doppelt so häufig, sagt aber nicht, wie häufig."),
  absolute: t("Wie viele von 100 Menschen es tatsächlich trifft. Erst diese Zahl zeigt, ob ein Risiko groß oder klein ist."),
});

/** A term with a short explanation that opens on click or tap. */
export function Term({ name, children }: { name: keyof ReturnType<typeof terms>; children: ReactNode }) {
  const [open, setOpen] = useState(false);
  const id = useId();
  return (
    <span className="term">
      <button type="button" aria-expanded={open} aria-describedby={open ? id : undefined}
        onClick={() => setOpen(!open)} onBlur={() => setOpen(false)}>
        {children}
      </button>
      {open && <span role="tooltip" id={id}>{terms()[name]}</span>}
    </span>
  );
}

/** The coarse range of a score, from the same cut-offs as the conclusion text. */
export function scoreBand(z: number) {
  return z <= -1.2816 ? 0 : z <= -0.5244 ? 1 : z < 0.5244 ? 2 : z < 1.2816 ? 3 : 4;
}
const BANDS: [number, number][] = [[0, 10], [10, 30], [30, 70], [70, 90], [90, 100]];
const bandLabels = () => [
  t("untere 10 %"),
  t("10–30 %"),
  t("mittlerer Bereich, 30–70 %"),
  t("70–90 %"),
  t("obere 10 %"),
];
/** A few words on what the range means for this kind of trait. */
export function scoreDirection(score: NonNullable<Finding["score"]>) {
  if (score.z == null) return "";
  const band = scoreBand(score.z);
  if (band === 2) return t("im Mittelfeld");
  const higher = band > 2;
  if (score.disease) return higher ? t("eher höhere Veranlagung") : t("eher niedrigere Veranlagung");
  return higher ? t("eher höhere Werte") : t("eher niedrigere Werte");
}

/** A genotype such as "AG" with each base in its colour; other calls stay text. */
export function Genotype({ call }: { call: string | null | undefined }) {
  if (!call) return <>–</>;
  if (!/^[ACGT]{1,2}$/.test(call)) return <>{call}</>;
  return (
    <span className="genotype">
      <span className="sr-only">{call}</span>
      {[...call].map((base, index) => (
        <span key={index} className={`base ${base}`} aria-hidden="true">{base}</span>
      ))}
    </span>
  );
}

export function StatusLabel({ status }: { status: Status }) {
  return (
    <span className={`status ${status}`}>
      <i />
      {statusLabels()[status]}
    </span>
  );
}

const confidenceLevel: Record<Confidence, number> = {
  high: 3,
  moderate: 2,
  low: 1,
};

export function ConfidenceMeter({ value }: { value: Confidence }) {
  const label = {
    high: t("Hohe Sicherheit"),
    moderate: t("Mittlere Sicherheit"),
    low: t("Geringe Sicherheit"),
  }[value];
  return (
    <span className="confidence" title={t("Einstufung der Katalogregel, keine persönliche Wahrscheinlichkeit.")}>
      <b aria-hidden="true">
        {[1, 2, 3].map((n) => (
          <i key={n} className={n <= confidenceLevel[value] ? "on" : ""} />
        ))}
      </b>
      {label}
    </span>
  );
}

/** Position of a genetic score in the study population, as a coarse range. */
export function ScoreMeter({ score }: { score: NonNullable<Finding["score"]> }) {
  const band = score.z == null ? null : scoreBand(score.z);
  return (
    <div className="score-meter">
      {band !== null && (
        <>
          <div className="track" aria-hidden="true">
            <span className="range" style={{ left: `${BANDS[band][0]}%`, width: `${BANDS[band][1] - BANDS[band][0]}%` }} />
            <span className="tick" style={{ left: "50%" }} />
          </div>
          <div className="scale" aria-hidden="true">
            <span>{t("niedriger")}</span>
            <span>{t("Mitte")}</span>
            <span>{t("höher")}</span>
          </div>
          <p>
            {t("Geschätzter Bereich")}: <b>{bandLabels()[band]}</b> · {scoreDirection(score)}
          </p>
          <p className="muted">
            {t("Grobe Schätzung mit geringer Sicherheit. Ein")}{" "}
            <Term name="percentile">{t("Perzentil")}</Term>{" "}
            {t("von 90 hieße: 90 % der Studienpopulation liegen darunter.")}
          </p>
        </>
      )}
      <p className="muted">
        {score.matched} / {score.total} <Term name="locus">{t("Genorte")}</Term>{" "}
        {t("des Scores sind in deiner Datei")} · GWAS Catalog {score.release}
      </p>
    </div>
  );
}

/** The most notable genetic scores, furthest from the middle first. */
export function ScoreOverview({
  findings,
  showMedical,
  onOpen,
}: {
  findings: Finding[];
  showMedical: boolean;
  onOpen: (finding: Finding) => void;
}) {
  const [all, setAll] = useState(false);
  const scored = findings.filter((f) => f.score?.z != null);
  const visible = scored
    .filter((f) => showMedical || !isMedical(f))
    .sort((a, b) => Math.abs(b.score!.z!) - Math.abs(a.score!.z!));
  if (!scored.length) return null;
  const hidden = scored.length - visible.length;
  const shown = all ? visible : visible.slice(0, 5);
  return (
    <section className="score-overview" aria-labelledby="score-heading">
      <header className="section-heading">
        <h2 id="score-heading">{t("Genetische Scores")}</h2>
      </header>
      <p className="muted">
        {scored.length} {t("Merkmale aus großen Studien, verglichen mit der Studienpopulation. Am weitesten von der Mitte zuerst. Jeder Score ist eine grobe Schätzung.")}
        {hidden > 0 && ` ${hidden} ${t("medizinische Scores sind ausgeblendet.")}`}
      </p>
      <ul>
        {shown.map((f) => {
          const band = scoreBand(f.score!.z!);
          return (
            <li key={f.id}>
              <button className="score-row" data-finding={f.id} onClick={() => onOpen(f)}>
                <span className="score-name">{resultText(f.title)}</span>
                <span className="mini-track" aria-hidden="true">
                  <i style={{ left: `${BANDS[band][0]}%`, width: `${BANDS[band][1] - BANDS[band][0]}%` }} />
                </span>
                <span className="score-read">
                  <span className="num">{bandLabels()[band]}</span>
                  <small>{scoreDirection(f.score!)}</small>
                </span>
              </button>
            </li>
          );
        })}
      </ul>
      {visible.length > 5 && (
        <button className="text-button more-findings" aria-expanded={all} onClick={() => setAll(!all)}>
          {all ? t("Weniger anzeigen") : `${t("Alle anzeigen")} (${visible.length})`}
        </button>
      )}
    </section>
  );
}

export const isMedical = (finding: Finding) =>
  Boolean(finding.clinical || finding.effect?.clinical);

/** The result the user may see in everyday words, respecting the medical opt-in. */
export function visibleConclusion(finding: Finding, showMedical: boolean) {
  if (!finding.conclusion) return null;
  if (isMedical(finding) && !showMedical) return null;
  return resultText(finding.headline ?? finding.conclusion);
}

/** The technical wording of the result, shown with the details when it differs. */
export function technicalConclusion(finding: Finding, showMedical: boolean) {
  if (!finding.conclusion || !finding.headline) return null;
  if (isMedical(finding) && !showMedical) return null;
  return resultText(finding.conclusion);
}

/** "About 13 in 100 people of European ancestry …" for a share from 0 to 1. */
export function shareText(share: number) {
  if (share >= 0.995) return t("Fast alle Menschen europäischer Herkunft haben dasselbe Ergebnis wie du.");
  if (share >= 0.01)
    return t("Etwa {n} von 100 Menschen europäischer Herkunft haben dasselbe Ergebnis wie du.")
      .replace("{n}", formatNumber(Math.round(share * 100)));
  if (share >= 0.0001) {
    const m = 1 / share;
    const step = 10 ** Math.max(0, Math.floor(Math.log10(m)) - 1);
    return t("Etwa 1 von {m} Menschen europäischer Herkunft hat dasselbe Ergebnis wie du.")
      .replace("{m}", formatNumber(Math.round(m / step) * step));
  }
  return t("Weniger als 1 von 10.000 Menschen europäischer Herkunft hat dasselbe Ergebnis wie du.");
}

/** The percentile as a count out of 100 people. */
export function percentileText(percentile: number) {
  return t("Von 100 Menschen der Studie haben etwa {n} einen niedrigeren Score als du.")
    .replace("{n}", formatNumber(Math.round(percentile)));
}

/** The gene name as a small label beside the title. */
export function GeneTag({ finding }: { finding: Finding }) {
  if (!finding.gene || finding.gene.split("/").some((g) => finding.title.includes(g))) return null;
  return <span className="gene-tag" title={t("Gen")}>{finding.gene}</span>;
}

/** What a result means in everyday words, when there is no rule text for it. */
function fallbackMeaning(finding: Finding, hidden: boolean): string | null {
  if (hidden) return null;
  if (finding.meaning) return resultText(finding.meaning);
  if (finding.method === "score") return null;
  if (finding.status === "missing")
    return t("Deine Datei enthält die nötigen Stellen nicht vollständig. Deshalb gibt es hier kein Ergebnis für dich.");
  if (finding.status === "research")
    return t("Hier gibt es nur einen Hinweis aus Studien, kein persönliches Ergebnis. Er sagt über dich allein wenig aus.");
  return null;
}

/** The finding explained in everyday words: the topic, the result, numbers, background, what to do. */
export function PlainWords({ finding, showMedical }: { finding: Finding; showMedical: boolean }) {
  const hidden = isMedical(finding) && !showMedical;
  const percentile = !hidden && finding.score?.percentile != null ? finding.score.percentile : null;
  const meaning = percentile != null
    ? `${percentileText(percentile)} ${scoreDirectionSentence(finding.score!)}`
    : fallbackMeaning(finding, hidden);
  const share = !hidden && finding.conclusion && finding.share != null ? shareText(finding.share) : null;
  const numbers = !hidden && finding.plain?.numbers ? resultText(finding.plain.numbers) : null;
  if (!finding.plain && !meaning) return null;
  return (
    <section className="plain-words" aria-label={t("In einfachen Worten")}>
      <dl>
        {finding.plain && (
          <div>
            <dt>{t("Worum es geht")}</dt>
            <dd>{resultText(finding.plain.about)}</dd>
          </div>
        )}
        {meaning && (
          <div className="meaning">
            <dt>{t("Was das für dich bedeutet")}</dt>
            <dd>{meaning}</dd>
          </div>
        )}
        {(share || numbers) && (
          <div>
            <dt>{t("In Zahlen")}</dt>
            <dd>
              {share && <p>{share}</p>}
              {numbers && <p>{numbers}</p>}
              {share && <small className="muted">{t("Häufigkeit aus gnomAD, Genome europäischer Herkunft.")}</small>}
            </dd>
          </div>
        )}
        {finding.plain?.background && (
          <div>
            <dt>{t("Gut zu wissen")}</dt>
            <dd>{resultText(finding.plain.background)}</dd>
          </div>
        )}
        {finding.plain && (
          <div>
            <dt>{t("Was du tun kannst")}</dt>
            <dd>
              {!hidden && finding.tip && <p className="tip">{resultText(finding.tip)}</p>}
              {resultText(finding.plain.action)}
            </dd>
          </div>
        )}
      </dl>
    </section>
  );
}

/** One sentence on what the score range means. */
function scoreDirectionSentence(score: NonNullable<Finding["score"]>) {
  if (score.z == null) return "";
  const band = scoreBand(score.z);
  if (band === 2) return t("Damit liegst du im Mittelfeld, wie die meisten Menschen.");
  return t("Das ist eine leichte Tendenz, keine Vorhersage: Die Gene erklären nur einen kleinen Teil der Unterschiede.");
}

const AREAS = ["medicines", "prevention", "nutrition", "everyday"] as const;
const areaLabels = () => ({
  medicines: t("Medikamente"),
  prevention: t("Vorsorge"),
  nutrition: t("Ernährung"),
  everyday: t("Alltag und Sport"),
});

/** Recommendations that follow from the personal results, grouped by area. */
export function Recommendations({
  findings,
  showMedical,
  onOpen,
}: {
  findings: Finding[];
  showMedical: boolean;
  onOpen: (finding: Finding) => void;
}) {
  const withTip = findings.filter((f) => f.tip && f.conclusion && f.area);
  const visible = withTip.filter((f) => showMedical || !isMedical(f));
  const hidden = withTip.length - visible.length;
  return (
    <section className="recommendations" aria-labelledby="recommendations-heading">
      <header className="section-heading">
        <h2 id="recommendations-heading">{t("Deine Empfehlungen")}</h2>
      </header>
      <p className="muted">
        {visible.length
          ? t("Was du aus deinen Ergebnissen machen kannst. Jede Empfehlung gilt für dein Ergebnis, nicht für alle Menschen.")
          : t("Aus deinen sichtbaren Ergebnissen folgt nichts, was du anders machen solltest.")}
        {hidden > 0 && ` ${hidden} ${t("weitere Empfehlungen gehören zu ausgeblendeten medizinischen Befunden.")}`}
      </p>
      {AREAS.map((area) => {
        const items = visible.filter((f) => f.area === area);
        if (!items.length) return null;
        return (
          <div key={area} className="recommendation-group">
            <h3>{areaLabels()[area]}</h3>
            <ul>
              {items.map((f) => (
                <li key={f.id}>
                  <button type="button" data-finding={f.id} onClick={() => onOpen(f)}>
                    <span className="recommendation-topic">{resultText(f.title)}</span>
                    <span>{resultText(f.tip!)}</span>
                  </button>
                </li>
              ))}
            </ul>
          </div>
        );
      })}
      <p className="muted small">
        {t("Roots Local ersetzt keine ärztliche Beratung. Medizinische Ergebnisse aus Verbraucherdaten müssen im Labor bestätigt werden.")}
      </p>
    </section>
  );
}

/** A short guide to the words used in the results. */
export function ReadingGuide() {
  const rows: [string, string][] = [
    [t("Gen"), terms().gene],
    [t("Variante"), terms().variant],
    [t("Zwei Kopien"), terms().copies],
    [t("Score"), terms().score],
    [t("Perzentil"), t("Ein Perzentil von 80 heißt: Von 100 Menschen der Studie haben etwa 80 einen niedrigeren Score als du. 50 ist genau die Mitte.")],
    [t("Relatives Risiko"), terms().relative],
    [t("Absolutes Risiko"), terms().absolute],
  ];
  return (
    <details className="reading-guide">
      <summary>{t("So liest du deine Ergebnisse")}</summary>
      <p>
        {t("Jeder Befund beginnt mit deinem Ergebnis in einem Satz. Darunter steht, worum es geht, was es für dich bedeutet, wie häufig es ist und was du tun kannst. Fachbegriffe und Messwerte stehen in den Details.")}
      </p>
      <dl>
        {rows.map(([term, text]) => (
          <div key={term}>
            <dt>{term}</dt>
            <dd>{text}</dd>
          </div>
        ))}
      </dl>
      <p className="muted">
        {t("Gene sind selten das Schicksal. Bei den meisten Merkmalen zählen Lebensstil, Umwelt und Zufall mehr als einzelne Varianten.")}
      </p>
    </details>
  );
}

export type OpenVariant = (finding: Finding, marker: MarkerCheck) => void;

export function Inspector({
  finding,
  showMedical,
  onShowMedical,
  onClose,
  openVariant,
  modal,
}: {
  finding: Finding;
  showMedical: boolean;
  onShowMedical: () => void;
  onClose: () => void;
  openVariant: OpenVariant;
  modal: boolean;
}) {
  const panel = useRef<HTMLElement>(null);
  usePanelFocus(panel, true, modal, onClose);
  const conclusion = visibleConclusion(finding, showMedical);
  const hidden = isMedical(finding) && !showMedical;
  return (
    <aside ref={panel} className="inspector" role={modal ? "dialog" : undefined}
      aria-modal={modal || undefined} aria-label={t("Befunddetails")} tabIndex={-1}>
      <header>
        <span>{t("Befund")}</span>
        <button type="button" data-initial-focus onClick={onClose} aria-label={t("Details schließen")}>
          <X size={20} aria-hidden="true" />
        </button>
      </header>
      <div className="body">
        <div className="meta">
          <StatusLabel status={hidden ? "research" : finding.status} />
          {isMedical(finding) && (
            <span className="medical">{t("Medizinisch")}</span>
          )}
        </div>
        <h2>{resultText(finding.title)} <GeneTag finding={finding} /></h2>
        {conclusion && <p className="answer">{conclusion}</p>}
        {hidden && (
          <div className="answer medical-hidden">
            <p>
              {t(
                "Dieser medizinische Befund ist ausgeblendet. Er stammt aus Verbraucherdaten und braucht eine Laborbestätigung.",
              )}
            </p>
            <button className="text-button" onClick={onShowMedical}>
              {t("Medizinische Befunde anzeigen")} <ArrowRight size={13} />
            </button>
          </div>
        )}
        {finding.confidence && !hidden && (
          <ConfidenceMeter value={finding.confidence} />
        )}
        <PlainWords finding={finding} showMedical={showMedical} />
        {finding.score && !hidden && <ScoreMeter score={finding.score} />}
        <p>{resultText(finding.summary)}</p>
        {!hidden && (
          <p className="interpretation">{resultText(finding.message)}</p>
        )}
        <dl className="definition">
          {technicalConclusion(finding, showMedical) && (
            <>
              <dt>{t("Fachlicher Befund")}</dt>
              <dd>{technicalConclusion(finding, showMedical)}</dd>
            </>
          )}
          <dt>{t("Evidenz")}</dt>
          <dd>{resultText(finding.evidence)}</dd>
          <dt>{t("Studienpopulation")}</dt>
          <dd>{resultText(finding.population)}</dd>
          <dt>{t("Grenzen")}</dt>
          <dd>{resultText(finding.limits)}</dd>
        </dl>
        <table className="marker-table">
          <thead>
            <tr>
              <th>Marker</th>
              <th><Term name="genotype">{t("Genotyp")}</Term></th>
              <th>{finding.score ? t("Wirkung") : t("Datenqualität")}</th>
            </tr>
          </thead>
          <tbody>
            {finding.checks.map((check) => (
              <tr key={check.id}>
                <td>
                  <button
                    className="text-button marker-link"
                    onClick={() => openVariant(finding, check)}
                    aria-label={`${t("Rohdaten durchsuchen")}: ${check.id}`}
                  >
                    {check.id} <ArrowRight size={12} />
                  </button>
                  <small>
                    {resultText(check.gene)}
                    {check.coordinate ? ` · ${check.coordinate}` : ""}
                  </small>
                </td>
                <td className="mono" data-label={t("Genotyp")}>{hidden ? "•••" : <Genotype call={check.call} />}</td>
                <td data-label={finding.score ? t("Wirkung") : t("Datenqualität")}>{resultText(check.status)}</td>
              </tr>
            ))}
          </tbody>
        </table>
        <SourceList sources={finding.sources} />
      </div>
    </aside>
  );
}


/** Sources as links that open in a new tab, with a copy button for the address. */
export function SourceList({ sources }: { sources: [string, string][] }) {
  const [copied, setCopied] = useState<string>();
  return (
    <div className="sources">
      <h3>{t("Quellen")}</h3>
      {sources.map(([label, url]) => (
        <div key={url}>
          <a href={url} target="_blank" rel="noopener noreferrer"
            title={t("Öffnet die Quelle in einem neuen Tab. Die Website sieht, welche Quelle du aufrufst.")}>
            {resultText(label)} <ExternalLink size={12} aria-hidden="true" />
          </a>
          <button
            className="text-button"
            onClick={async () => {
              try {
                await navigator.clipboard.writeText(url);
                setCopied(url);
              } catch {
                setCopied(undefined);
              }
            }}
          >
            {copied === url ? t("Adresse kopiert") : t("Adresse kopieren")}
          </button>
        </div>
      ))}
    </div>
  );
}
