import { useEffect, useMemo, useState } from "react";
import { Stethoscope } from "lucide-react";
import { formatNumber, resultText, t } from "./locale";
import { AskDna, areas as lifeAreas } from "./life";
import { ConfidenceMeter, isMedical, visibleConclusion } from "./finding-ui";
import type { Confidence, Context, Finding, LifeArea, Report, Step, When } from "./types";
import { FileCheck } from "./file-check";
import { AncestryPanel } from "./ancestry-view";
import { LineagePanel } from "./lineage-view";

const whenOrder: When[] = ["now", "checkup", "yearly", "situation", "habit"];
const whenLabel = (when: When) =>
  ({
    now: t("Jetzt"),
    checkup: t("Beim nächsten Arzttermin"),
    yearly: t("Regelmäßig"),
    situation: t("Wenn es dich betrifft"),
    habit: t("Im Alltag"),
  })[when];

const ages = (): [NonNullable<Context["age"]>, string][] => [
  ["under-30", t("unter 30")],
  ["30-49", t("30 bis 49")],
  ["50-69", t("50 bis 69")],
  ["70-plus", t("70 und älter")],
];

/** Optional facts about the reader that put the fitting steps first. Kept only in this tab. */
function ContextForm({ model, onChange }: { model: Report; onChange: (context: Context) => void }) {
  // Shown at once; the steps follow when the engine has ordered them.
  const [context, setContext] = useState(model.context);
  useEffect(() => setContext(model.context), [model.context]);
  const set = (patch: Partial<Context>) => {
    const next = { ...context, ...patch };
    setContext(next);
    onChange(next);
  };
  const given = [context.age, context.sex, context.smoking].filter((v) => v !== null).length + context.medicines.length;
  return (
    <details className="context-form" open={given > 0 || undefined}>
      <summary>
        {t("Angaben zu dir ergänzen")}
        {given > 0 && <span className="muted"> ({formatNumber(given)})</span>}
      </summary>
      <p className="muted">
        {t("Freiwillig. Passende Schritte rücken nach vorn; Ergebnisse ändern sich nicht. Die Angaben bleiben nur in diesem Tab und werden nicht gespeichert.")}
      </p>
      <div className="context-fields">
        <label className="field">
          {t("Alter")}
          <select value={context.age ?? ""} onChange={(e) => set({ age: (e.target.value || null) as Context["age"] })}>
            <option value="">{t("keine Angabe")}</option>
            {ages().map(([value, label]) => (
              <option key={value} value={value}>{label}</option>
            ))}
          </select>
        </label>
        <label className="field">
          {t("Geschlecht")}
          <select value={context.sex ?? ""} onChange={(e) => set({ sex: (e.target.value || null) as Context["sex"] })}>
            <option value="">{t("keine Angabe")}</option>
            <option value="female">{t("weiblich")}</option>
            <option value="male">{t("männlich")}</option>
          </select>
        </label>
        <label className="field">
          {t("Rauchen")}
          <select
            value={context.smoking === null ? "" : context.smoking ? "yes" : "no"}
            onChange={(e) => set({ smoking: e.target.value === "" ? null : e.target.value === "yes" })}
          >
            <option value="">{t("keine Angabe")}</option>
            <option value="yes">{t("ja")}</option>
            <option value="no">{t("nein")}</option>
          </select>
        </label>
      </div>
      <fieldset className="context-medicines">
        <legend>{t("Medikamente, die du gerade nimmst")}</legend>
        {model.context_medicines.map(([id, name]) => (
          <label key={id}>
            <input
              type="checkbox"
              checked={context.medicines.includes(id)}
              onChange={(e) =>
                set({
                  medicines: e.target.checked
                    ? [...context.medicines, id]
                    : context.medicines.filter((m) => m !== id),
                })
              }
            />
            {resultText(name)}
          </label>
        ))}
      </fieldset>
    </details>
  );
}

/** Where a person lies among 100 people, as a dot on a line. */
export function Spread({ percentile }: { percentile: number }) {
  const value = Math.round(percentile);
  return (
    <span className="spread" role="img" aria-label={`${value} ${t("von 100 Menschen liegen unter dir")}`}>
      <span className="spread-line" />
      <span className="spread-mid" />
      <span className="spread-dot" style={{ left: `${value}%` }} />
    </span>
  );
}

/** The short result; a score's headline names only the direction, so the topic leads. */
function headlineOf(finding: Finding, showMedical: boolean) {
  const text = finding.headline ?? visibleConclusion(finding, showMedical);
  if (!text) return resultText(finding.title);
  return finding.score ? `${resultText(finding.title)}: ${resultText(text)}` : resultText(text);
}

function Helix() {
  return (
    <svg className="helix-art" viewBox="0 0 420 300" aria-hidden="true">
      <path className="strand a" d="M20 60 C 120 60, 120 240, 220 240 S 320 60, 400 60" />
      <path className="strand b" d="M20 240 C 120 240, 120 60, 220 60 S 320 240, 400 240" />
      <g className="rungs">
        <line x1="60" y1="74" x2="60" y2="226" />
        <line x1="100" y1="110" x2="100" y2="190" />
        <line x1="180" y1="200" x2="180" y2="100" />
        <line x1="260" y1="110" x2="260" y2="190" />
        <line x1="300" y1="80" x2="300" y2="220" />
        <line x1="360" y1="100" x2="360" y2="200" />
      </g>
      <circle className="spot" cx="220" cy="240" r="16" />
    </svg>
  );
}

/** The person's own letters at the positions behind their everyday results:
 * two per position, one from each parent, in the colours of the four bases. */
function GenomeStrip({ findings, onOpen }: { findings: Finding[]; onOpen: (finding: Finding) => void }) {
  const picks = findings
    .filter((f) => f.status === "personal" && f.conclusion && !isMedical(f) && !f.score)
    .map((f) => ({ finding: f, check: f.checks.find((c) => c.call && /^[ACGT]{2}$/.test(c.call)) }))
    .filter((p): p is { finding: Finding; check: Finding["checks"][number] } => !!p.check)
    .slice(0, 10);
  if (picks.length < 4) return <Helix />;
  return (
    <figure className="genome-strip">
      <ol aria-label={t("Deine Buchstaben an {n} Stellen").replace("{n}", formatNumber(picks.length))}>
        {picks.map(({ finding, check }) => (
          <li key={finding.id}>
            <button onClick={() => onOpen(finding)} title={`${resultText(finding.title)} · ${check.id}`}>
              <span className="pair" aria-hidden="true">
                {check.call!.split("").map((base, i) => (
                  <span key={i} className={`letter ${base}`}>{base}</span>
                ))}
              </span>
              <span className="gene">{check.gene.split(/[\s/]/)[0]}</span>
              <span className="sr-only">{resultText(finding.title)}: {check.call}</span>
            </button>
          </li>
        ))}
      </ol>
      <figcaption>{t("Deine Buchstaben: je einer von Mutter und Vater")}</figcaption>
    </figure>
  );
}

export function Overview({
  model,
  showMedical,
  selectedArea,
  onShowMedical,
  onOpen,
  onSelectArea,
  onOpenPass,
  onContext,
  onOpenScores,
  onShowMissing,
}: {
  model: Report;
  showMedical: boolean;
  selectedArea?: LifeArea;
  onShowMedical: () => void;
  onOpen: (finding: Finding) => void;
  onSelectArea: (area: LifeArea | undefined) => void;
  onOpenPass: () => void;
  onContext: (context: Context) => void;
  onOpenScores: () => void;
  onShowMissing: () => void;
}) {
  const byId = useMemo(
    () => new Map(model.findings.map((finding) => [finding.id, finding])),
    [model],
  );
  const ranked = model.overview.findings.filter(
    (entry) => (showMedical || !entry.clinical) && byId.has(entry.id),
  );
  const visible = (id: string) => {
    const finding = byId.get(id);
    return !!finding && (showMedical || !isMedical(finding));
  };
  const steps: Step[] = model.overview.steps
    .filter((step) => showMedical || !step.clinical)
    .map((step) => ({ ...step, reasons: step.reasons.filter(visible) }))
    .filter((step) => step.reasons.length > 0);
  const top = ranked.slice(0, 5).map((entry) => ({ entry, finding: byId.get(entry.id)! }));
  const topIds = new Set(top.map(({ entry }) => entry.id));
  const all = ranked.map((entry) => ({ entry, finding: byId.get(entry.id)! }));
  const careAreas: LifeArea[] = ["medicines", "health", "heart"];
  const columns = [
    {
      id: "act",
      title: t("Handeln"),
      text: t("Hier lohnt sich ein Schritt."),
      items: all.filter(({ entry }) => entry.action),
    },
    {
      id: "know",
      title: t("Gut zu wissen"),
      text: t("Für später, etwa beim Arzt oder in der Apotheke."),
      items: all.filter(({ entry }) => !entry.action && careAreas.includes(entry.area)),
    },
    {
      id: "curious",
      title: t("Neugier"),
      text: t("Aussehen, Sinne, Herkunft und Alltag."),
      items: all.filter(({ entry }) => !entry.action && !careAreas.includes(entry.area)),
    },
  ];
  const areas = lifeAreas()
    .map((area) => {
      const all = ranked.filter((entry) => entry.area === area.id);
      // Entries not already shown at the top come first, so a card adds something.
      const entries = [
        ...all.filter((entry) => !topIds.has(entry.id)),
        ...all.filter((entry) => topIds.has(entry.id)),
      ];
      const lead = entries[0] && byId.get(entries[0].id);
      return {
        ...area,
        count: all.length,
        lead,
        others: entries.slice(1, 3).map((entry) => byId.get(entry.id)!),
        // The step that follows from this area's own results.
        step: steps.find((step) => step.reasons.some((id) => all.some((entry) => entry.id === id))),
      };
    })
    .filter((area) => area.count > 0);
  const hiddenMedical = showMedical
    ? 0
    : model.overview.findings.filter((entry) => entry.clinical).length;
  const scores = ranked
    .map((entry) => byId.get(entry.id)!)
    .filter((finding) => finding.score?.percentile != null)
    .sort(
      (a, b) =>
        Math.abs(b.score!.percentile! - 50) - Math.abs(a.score!.percentile! - 50),
    )
    .slice(0, 6);
  // Phones show three per column, so the overview stays a few screens long.
  const shown = typeof matchMedia === "function" && matchMedia("(max-width: 760px)").matches ? 3 : 4;
  const counts = ranked.reduce(
    (sum, entry) => {
      const confidence = byId.get(entry.id)?.confidence;
      if (confidence) sum[confidence] += 1;
      return sum;
    },
    { high: 0, moderate: 0, low: 0 } as Record<Confidence, number>,
  );
  const reasonNames = (step: Step) =>
    step.reasons
      .slice(0, 3)
      .map((id) => byId.get(id)!)
      .map((finding) => ({ finding, label: headlineOf(finding, showMedical) }));

  return (
    <div className="overview">
      <section className="hero-band" aria-labelledby="overview-title">
        <div className="hero-copy">
          {model.example && <p className="hero-note">{t("Synthetisches Beispielprofil")}</p>}
          <h1 id="overview-title">{t("Was deine DNA für deinen Alltag bedeutet")}</h1>
          <p className="hero-sum">
            <b>{formatNumber(ranked.length)}</b> {t("Ergebnisse in")}{" "}
            <b>{formatNumber(areas.length)}</b>{" "}
            {steps.length > 0 ? (
              <>
                {t("Lebensbereichen,")} <b>{formatNumber(steps.length)}</b> {t("Vorschläge für dich.")}
              </>
            ) : (
              t("Lebensbereichen.")
            )}
          </p>
          <AskDna
            findings={model.findings}
            showMedical={showMedical}
            onShowMedical={onShowMedical}
            onOpen={onOpen}
          />
        </div>
        <GenomeStrip findings={ranked.map((e) => byId.get(e.id)!).filter(Boolean)} onOpen={onOpen} />
      </section>

      {hiddenMedical > 0 && (
        <section className="medical-hint" aria-label={t("Gesundheit und Medikamente")}>
          <Stethoscope size={22} aria-hidden="true" />
          <p>
            <b>
              {formatNumber(hiddenMedical)} {t("Ergebnisse zu Gesundheit und Medikamenten sind ausgeblendet.")}
            </b>{" "}
            {t("Sie sind keine Diagnose. Was davon wichtig ist, bestätigt nur ein Labortest beim Arzt.")}
          </p>
          <button className="button secondary" onClick={onShowMedical}>
            {t("Einblenden")}
          </button>
        </section>
      )}

      <FileCheck model={model} onShowMissing={onShowMissing} />

      {columns.some((c) => c.items.length > 0) && (
        <section className="priority" aria-labelledby="priority-heading">
          <h2 id="priority-heading" className="sr-only">{t("Das Wichtigste zuerst")}</h2>
          {columns.filter((c) => c.items.length > 0 || (c.id === "act" && hiddenMedical > 0)).map((column) => (
            <div key={column.id} className="priority-column" data-column={column.id}>
              <header>
                <h3>{column.title}</h3>
                <p>{column.text}</p>
              </header>
              {column.items.length ? (
                <ol>
                  {column.items.slice(0, shown).map(({ entry, finding }) => {
                    const area = lifeAreas().find((a) => a.id === entry.area)!;
                    const step = steps.find((s) => s.id === entry.action);
                    return (
                      <li key={finding.id} data-area={entry.area}>
                        <button className="priority-item" data-finding={finding.id} onClick={() => onOpen(finding)}>
                          <span className="area-mark" aria-hidden="true">
                            <area.Icon size={16} />
                          </span>
                          <span className="priority-text">
                            <strong>{headlineOf(finding, showMedical)}</strong>
                            {step ? <small className="do-line">{resultText(step.title)}</small> : <small>{area.label}</small>}
                          </span>
                          {finding.confidence && <ConfidenceMeter value={finding.confidence} />}
                        </button>
                      </li>
                    );
                  })}
                </ol>
              ) : (
                <p className="priority-empty">
                  {column.id === "act" && hiddenMedical > 0
                    ? t("Medizinische Ergebnisse sind ausgeblendet.")
                    : t("Nichts in dieser Spalte.")}
                </p>
              )}
              {column.items.length > shown && (
                <p className="muted priority-more">
                  {t("und {n} weitere").replace("{n}", formatNumber(column.items.length - shown))}
                </p>
              )}
            </div>
          ))}
        </section>
      )}

      {model.ancestry && (
        <AncestryPanel
          view={model.ancestry}
          onOpen={() => {
            const finding = byId.get("genome-ancestry");
            if (finding) onOpen(finding);
          }}
        />
      )}

      {model.lineages && <LineagePanel lineages={model.lineages} compact />}

      {areas.length > 0 && (
        <section aria-labelledby="areas-heading">
          <h2 id="areas-heading">{t("Deine Lebensbereiche")}</h2>
          <div className="area-grid">
            {areas.map((area) => (
              <article key={area.id} className="area-card" data-area={area.id}
                aria-current={selectedArea === area.id ? "true" : undefined}>
                <header>
                  <area.Icon size={18} aria-hidden="true" />
                  <span>{area.label}</span>
                  <span className="area-count">{formatNumber(area.count)}</span>
                </header>
                {area.lead && (
                  <button className="area-lead" onClick={() => onOpen(area.lead!)}>
                    {headlineOf(area.lead, showMedical)}
                  </button>
                )}
                {area.others.length > 0 && (
                  <ul className="area-more">
                    {area.others.map((finding) => (
                      <li key={finding.id}>
                        <button onClick={() => onOpen(finding)}>{headlineOf(finding, showMedical)}</button>
                      </li>
                    ))}
                  </ul>
                )}
                {area.step && (
                  <div className="area-do">
                    <b>{t("Das kannst du tun")}</b>
                    <span>{resultText(area.step.title)}</span>
                  </div>
                )}
                <button
                  className="area-open"
                  onClick={() =>
                    area.id === "medicines"
                      ? onOpenPass()
                      : onSelectArea(selectedArea === area.id ? undefined : area.id)
                  }
                >
                  {area.id === "medicines"
                    ? t("Medikamentenpass öffnen")
                    : selectedArea === area.id
                      ? t("Liste schließen")
                      : `${t("Alle anzeigen")} (${formatNumber(area.count)})`}
                </button>
              </article>
            ))}
          </div>
        </section>
      )}

      {steps.length > 0 && (
        <section className="next-steps" aria-labelledby="steps-heading">
          <h2 id="steps-heading">{t("Deine nächsten Schritte")}</h2>
          <ContextForm model={model} onChange={onContext} />
          <div className="step-columns">
            {whenOrder
              .map((when) => ({ when, items: steps.filter((step) => step.when === when) }))
              .filter((group) => group.items.length > 0)
              .map((group) => (
                <div key={group.when} className="step-group">
                  <h3>{whenLabel(group.when)}</h3>
                  <ul>
                    {group.items.map((step) => (
                      <li key={step.id} data-area={step.area} className={step.fits.length > 0 ? "fits" : undefined}>
                        <strong>{resultText(step.title)}</strong>
                        <span>{resultText(step.short)}</span>
                        {step.fits.length > 0 && (
                          <span className="step-fits">
                            {t("Passt zu deinen Angaben:")} {step.fits.map(resultText).join(" ")}
                          </span>
                        )}
                        <span className="step-why">
                          {t("Weil:")}{" "}
                          {reasonNames(step).map(({ finding, label }, i) => (
                            <span key={finding.id}>
                              {i > 0 && ", "}
                              <button className="text-button" onClick={() => onOpen(finding)}>
                                {label}
                              </button>
                            </span>
                          ))}
                        </span>
                      </li>
                    ))}
                  </ul>
                </div>
              ))}
          </div>
        </section>
      )}

      <div className="overview-pair">
        {scores.length > 0 && (
          <section className="spread-list" aria-labelledby="spread-heading">
            <h2 id="spread-heading">{t("Wo du im Vergleich liegst")}</h2>
            <p className="muted">{t("Der Punkt zeigt, wie viele von 100 Menschen einen niedrigeren Wert haben. Die Mitte ist 50.")}</p>
            <ul>
              {scores.map((finding) => (
                <li key={finding.id}>
                  <button onClick={() => onOpen(finding)}>
                    <span>{resultText(finding.title)}</span>
                    <Spread percentile={finding.score!.percentile!} />
                    <b className="num">{Math.round(finding.score!.percentile!)}</b>
                  </button>
                </li>
              ))}
            </ul>
            <button className="text-button" onClick={onOpenScores}>
              {t("Alle Vergleiche ansehen")}
            </button>
          </section>
        )}
        <section className="sure-card" aria-labelledby="sure-heading">
          <h2 id="sure-heading">{t("Wie sicher ist das?")}</h2>
          <p>{t("Die Punkte zeigen, wie gut die Forschung ist. Nicht, wie wichtig das Thema ist.")}</p>
          <ul>
            {(["high", "moderate", "low"] as const).map((level) => (
              <li key={level}>
                <ConfidenceMeter value={level} />
                <span className="num">{formatNumber(counts[level])}</span>
              </li>
            ))}
          </ul>
        </section>
      </div>
    </div>
  );
}
