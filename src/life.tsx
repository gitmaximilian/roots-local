import { useMemo, useState } from "react";
import {
  Activity,
  Eye,
  Globe,
  HeartPulse,
  Moon,
  Pill,
  Search,
  Stethoscope,
  Utensils,
  type LucideIcon,
} from "lucide-react";
import { getLanguage, resultText, t } from "./locale";
import { clearWinner, prepare, search } from "./search";
import { ConfidenceMeter, GeneTag, isMedical, visibleConclusion } from "./finding-ui";
import type { Confidence, Finding, LifeArea } from "./types";

export type AreaId = LifeArea;

/** The everyday areas, in the order the app shows them. */
export const areas = (): {
  id: AreaId;
  label: string;
  Icon: LucideIcon;
}[] => [
  { id: "food", label: t("Essen & Trinken"), Icon: Utensils },
  { id: "heart", label: t("Herz & Kreislauf"), Icon: HeartPulse },
  { id: "mind", label: t("Schlaf & Kopf"), Icon: Moon },
  { id: "body", label: t("Bewegung & Körper"), Icon: Activity },
  { id: "medicines", label: t("Medikamente"), Icon: Pill },
  { id: "looks", label: t("Aussehen & Sinne"), Icon: Eye },
  { id: "origins", label: t("Herkunft"), Icon: Globe },
  { id: "health", label: t("Gesundheit"), Icon: Stethoscope },
];

/** Everyday area of a finding, the same split the core uses for the overview. */
export function areaOf(finding: Finding): AreaId {
  const section = finding.section;
  const chapter = section.slice(0, 2);
  if (chapter === "15") return "medicines";
  if (chapter === "07") return "food";
  if (chapter === "09" || section.startsWith("16.3")) return "heart";
  if (chapter === "08" || chapter === "12") return "mind";
  if (chapter === "06" || section.startsWith("04.4")) return "body";
  if (chapter === "04" || chapter === "05") return "looks";
  if (["01", "02", "03"].includes(chapter)) return "origins";
  return "health";
}

const confidenceValue: Record<Confidence, number> = {
  high: 1,
  moderate: 0.66,
  low: 0.33,
};

/** Conclusions as a compact list, grouped by life area when no area is chosen. */
export function ResultList({
  findings,
  showMedical,
  inspected,
  grouped,
  limit,
  onOpen,
}: {
  findings: Finding[];
  showMedical: boolean;
  inspected?: string;
  grouped: boolean;
  limit?: number;
  onOpen: (finding: Finding) => void;
}) {
  const [all, setAll] = useState(false);
  const order = areas().map((area) => area.id);
  const sorted = [...findings].sort(
    (a, b) =>
      order.indexOf(areaOf(a)) - order.indexOf(areaOf(b)) ||
      confidenceValue[b.confidence ?? "low"] - confidenceValue[a.confidence ?? "low"],
  );
  const shown = limit && !all ? sorted.slice(0, limit) : sorted;
  const sections = grouped
    ? areas()
        .map((area) => ({ area, items: shown.filter((f) => areaOf(f) === area.id) }))
        .filter((entry) => entry.items.length)
    : [{ area: undefined, items: shown }];
  return (
    <div className="result-list">
      {sections.map(({ area, items }) => (
        <div className="result-group" key={area?.id ?? "all"} data-area={area?.id}>
          {area && <h3>{area.label}</h3>}
          <ul>
            {items.map((finding) => (
              <li key={finding.id} data-area={areaOf(finding)}>
                <button
                  data-finding={finding.id}
                  className={inspected === finding.id ? "active" : ""}
                  aria-pressed={inspected === finding.id}
                  onClick={() => onOpen(finding)}
                >
                  <span className="result-title">
                    {resultText(finding.title)} <GeneTag finding={finding} />
                    {isMedical(finding) && <span className="medical">{t("Medizinisch")}</span>}
                  </span>
                  <span className="result-answer">{visibleConclusion(finding, showMedical)}</span>
                  {finding.meaning && visibleConclusion(finding, showMedical) && (
                    <span className="result-meaning">{resultText(finding.meaning)}</span>
                  )}
                  {finding.confidence && <ConfidenceMeter value={finding.confidence} />}
                </button>
              </li>
            ))}
          </ul>
        </div>
      ))}
      {limit && sorted.length > limit && (
        <button className="text-button more-findings" aria-expanded={all} onClick={() => setAll(!all)}>
          {all ? t("Weniger anzeigen") : `${t("Alle anzeigen")} (${sorted.length})`}
        </button>
      )}
    </div>
  );
}


/** Search documents for findings: both languages, questions, genes, and markers. */
function findingIndex(findings: Finding[]) {
  return prepare(
    findings.map((finding) => ({
      id: finding.id,
      group: "finding" as const,
      value: finding,
      genes: finding.checks.map((check) => check.gene),
      markers: finding.checks.map((check) => check.id),
      fields: [
        { text: `${finding.title} ${resultText(finding.title)}`, weight: 3 },
        {
          text: (finding.questions ?? []).flatMap((q) => [q, resultText(q)]).join(" "),
          weight: 2.5,
        },
        { text: `${finding.summary} ${resultText(finding.summary)}`, weight: 0.8 },
      ],
    })),
  );
}

/**
 * Finds the catalog rule a question is about. Returns an answer only when one
 * finding clearly ranks first; otherwise up to three candidates to choose from.
 * Every meaningful word of the question has to match the finding, so a
 * question about something the catalog does not cover gets no answer.
 */
export function answer(query: string, findings: Finding[]) {
  const hits = search(query, findingIndex(findings), 8);
  const winner = clearWinner(hits);
  return {
    finding: winner?.doc.value,
    options: winner ? [] : hits.slice(0, 3).map((hit) => hit.doc.value),
  };
}

export function AskDna({
  findings,
  showMedical,
  onShowMedical,
  onOpen,
}: {
  findings: Finding[];
  showMedical: boolean;
  onShowMedical: () => void;
  onOpen: (finding: Finding) => void;
}) {
  const [query, setQuery] = useState("");
  const [asked, setAsked] = useState<{ findingId?: string; options: string[] }>();
  const suggestions = useMemo(
    () =>
      findings
        .filter(
          (f) =>
            f.questions?.length &&
            f.conclusion &&
            (showMedical || !isMedical(f)),
        )
        .slice(0, 4)
        .map((f) => ({ question: resultText(f.questions![0]), finding: f })),
    // The language changes the question text.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [findings, showMedical, getLanguage()],
  );
  function ask(value: string, finding?: Finding) {
    setQuery(value);
    const result = finding ? { finding, options: [] } : answer(value, findings);
    setAsked({ findingId: result.finding?.id, options: result.options.map((f) => f.id) });
  }
  const found = findings.find((finding) => finding.id === asked?.findingId);
  const hidden = found && isMedical(found) && !showMedical;
  const conclusion = found && visibleConclusion(found, showMedical);
  return (
    <section className="ask" aria-label={t("Frag deine DNA")}>
      <h2>{t("Frag deine DNA")}</h2>
      <p className="ask-help">{t("Stell eine Alltagsfrage, etwa zu Milch, Kaffee oder Sonne. Die Antwort zeigt, was deine Datei dazu hergibt und wo die Grenzen liegen.")}</p>
      <form
        className="ask-field"
        onSubmit={(event) => {
          event.preventDefault();
          if (query.trim()) ask(query.trim());
        }}
      >
        <Search size={16} />
        <input
          id="ask-input"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={t("Zum Beispiel: Vertrage ich Milch?")}
          aria-label={t("Frage an deine DNA")}
        />
        <button
          className="button compact"
          type="submit"
          disabled={!query.trim()}
        >
          {t("Fragen")}
        </button>
      </form>
      <div className="chips">
        {suggestions.map(({ question, finding }) => (
          <button key={finding.id} onClick={() => ask(question, finding)}>
            {question}
          </button>
        ))}
      </div>
      {asked && (
        <div className="ask-answer" role="status">
          {!found && asked.options.length > 0 && (
            <>
              <p>{t("Meintest du eines dieser Themen?")}</p>
              <div className="chips">
                {asked.options
                  .map((id) => findings.find((finding) => finding.id === id))
                  .filter((finding): finding is Finding => !!finding)
                  .map((finding) => (
                    <button key={finding.id} onClick={() => ask(query, finding)}>
                      {resultText(finding.title)}
                    </button>
                  ))}
              </div>
            </>
          )}
          {!found && asked.options.length === 0 && (
            <p>
              {t(
                "Dazu gibt es noch keine Regel im Katalog. Versuche es mit einem Merkmal, einem Gen oder einer der Fragen oben.",
              )}
            </p>
          )}
          {found && (
            <>
              <span className="ask-topic">{resultText(found.title)}</span>
              {conclusion && <strong>{conclusion}</strong>}
              {conclusion && found.meaning && <p>{resultText(found.meaning)}</p>}
              {conclusion && found.plain && (
                <p><b>{t("Was du tun kannst")}:</b> {resultText(found.plain.action)}</p>
              )}
              {conclusion && <p>{resultText(found.limits)}</p>}
              {hidden && (
                <p>
                  {t(
                    "Die Antwort ist ein medizinischer Befund und ist ausgeblendet.",
                  )}{" "}
                  <button className="text-button" onClick={onShowMedical}>
                    {t("Medizinische Befunde anzeigen")}
                  </button>
                </p>
              )}
              {!conclusion && !hidden && (
                <p>
                  {t(
                    "Zu dieser Frage kann deine Datei noch keine Schlussfolgerung stützen.",
                  )}{" "}
                  {resultText(found.message)}
                </p>
              )}
              <span className="ask-foot">
                {found.confidence && !hidden && (
                  <ConfidenceMeter value={found.confidence} />
                )}
                <button className="text-button" onClick={() => onOpen(found)}>
                  {t("Details und Quellen")}
                </button>
              </span>
            </>
          )}
        </div>
      )}
    </section>
  );
}
