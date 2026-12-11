import { useState } from "react";
import { formatNumber, resultText, t } from "./locale";
import type { Finding, Report } from "./types";

/** Chromosome lengths in GRCh37, in million bases. */
const LENGTHS: [string, number][] = [
  ["1", 249], ["2", 243], ["3", 198], ["4", 191], ["5", 181], ["6", 171],
  ["7", 159], ["8", 146], ["9", 141], ["10", 136], ["11", 135], ["12", 134],
  ["13", 115], ["14", 107], ["15", 103], ["16", 90], ["17", 81], ["18", 78],
  ["19", 59], ["20", 63], ["21", 48], ["22", 51], ["X", 155], ["Y", 59],
];

/** Findings that come from catalog rules, not from scores or the whole file. */
export const isRule = (f: Finding) => !f.study && !["score", "gwas", "genome"].includes(f.method ?? "");

/** A rule result is missing because the chip does not read its positions. */
export const notOnChip = (f: Finding) =>
  f.status === "missing" && f.checks.length > 0 && f.checks.every((c) => c.status === "Position fehlt");

/** How well the file can be read: lead sentence, three numbers, and a karyogram of the rows. */
export function FileCheck({ model, onShowMissing }: { model: Report; onShowMissing: () => void }) {
  const [open, setOpen] = useState(false);
  const s = model.summary;
  const called = s.rows - s.no_call;
  const rate = s.rows ? called / s.rows : 0;
  const rules = model.findings.filter(isRule);
  const read = rules.filter((f) => f.status !== "missing").length;
  const absent = rules.filter(notOnChip);
  const counts = new Map(s.chromosomes);
  const density = LENGTHS.map(([name, mb]) => (counts.get(name) ?? 0) / mb);
  const top = Math.max(...density.slice(0, 22), 1);
  const small = s.rows < 100_000;
  const verdict = !s.build
    ? t("Das Referenzgenom fehlt. Bestätige es, dann wird ausgewertet.")
    : rate >= 0.99 && !small
      ? t("Sehr gut lesbar")
      : rate >= 0.97 && !small
        ? t("Gut lesbar")
        : small
          ? t("Kleine Datei: nur ein Teil ist auswertbar")
          : t("Eingeschränkt lesbar");
  const sex = s.sex_check.pattern === "xx" ? "XX" : s.sex_check.pattern === "xy" ? "XY" : "–";
  return (
    <section className="file-check" aria-labelledby="file-check-heading">
      <div className="file-check-text">
        <h2 id="file-check-heading">{t("Deine Datei")}</h2>
        <p className="file-verdict">{verdict}</p>
        <dl className="file-stats">
          <div>
            <dt>{t("Gelesene Stellen")}</dt>
            <dd>
              <b className="num">{formatNumber(Math.round(rate * 1000) / 10, 1)} %</b>
              <small>{formatNumber(called)} {t("von")} {formatNumber(s.rows)}</small>
            </dd>
          </div>
          <div>
            <dt>{t("Regeln mit Ergebnis")}</dt>
            <dd>
              <b className="num">{formatNumber(read)}</b>
              <small>{t("von")} {formatNumber(rules.length)}</small>
            </dd>
          </div>
          <div>
            <dt>{t("Chromosomen X und Y")}</dt>
            <dd>
              <b className="num">{sex}</b>
              <small>{sex === "–" ? t("nicht bestimmbar") : t("aus dem X-Muster")}</small>
            </dd>
          </div>
        </dl>
        <p className="muted file-meta">
          {s.build ?? t("Referenzgenom unbekannt")}
          {s.assumed_build && ` (${t("von dir bestätigt")})`}
          {" · "}{resultText(s.strand)}
          {s.source && ` · ${s.source}`}
          {s.conflicts > 0 && ` · ${formatNumber(s.conflicts)} ${t("widersprüchliche Stellen")}`}
        </p>
        {absent.length > 0 && (
          <div className="file-absent">
            <button className="text-button" aria-expanded={open} onClick={() => setOpen(!open)}>
              {formatNumber(absent.length)} {t("Regeln sind nicht auf deinem Chip")}
            </button>
            {open && (
              <>
                <ul>
                  {absent.slice(0, 12).map((f) => (
                    <li key={f.id}>{resultText(f.title)}</li>
                  ))}
                </ul>
                {absent.length > 12 && (
                  <button className="text-button" onClick={onShowMissing}>
                    {t("Alle in den Kapiteln ansehen")}
                  </button>
                )}
              </>
            )}
          </div>
        )}
      </div>
      <figure className="karyogram" aria-label={t("Gelesene Stellen je Chromosom")}>
        <div className="karyo-bars">
          {LENGTHS.map(([name, mb], i) => {
            const value = density[i] / top;
            return (
              <span key={name} className="karyo-chr" title={`${t("Chromosom")} ${name}: ${formatNumber(counts.get(name) ?? 0)}`}>
                <span className="karyo-body" style={{ height: `${(mb / 249) * 100}%` }}>
                  <span className="karyo-fill" style={{ opacity: counts.get(name) ? 0.25 + 0.75 * Math.min(1, value) : 0 }} />
                  <span className="karyo-centromere" />
                </span>
                <small>{name}</small>
              </span>
            );
          })}
        </div>
        <figcaption className="muted">{t("Je dunkler, desto mehr Stellen pro Chromosom.")}</figcaption>
      </figure>
    </section>
  );
}
