import { useEffect, useState } from "react";
import { getLanguage, t } from "./locale";
import type { Finding, MedicineEntry, MedicineLevel } from "./types";
import { passUrl, qrRows } from "./pass-link";
export { passUrl, qrRows, readPass } from "./pass-link";

export const levelLabels = (): Record<MedicineLevel, string> => ({
  strong: t("Vorher ärztlich klären"),
  check: t("Dosis prüfen lassen"),
  unclear: t("Nicht eindeutig"),
  usual: t("Übliche Dosis"),
});

const drugName = (drug: [string, string]) => (getLanguage() === "de" ? drug[0] : drug[1]);

/** One row per drug group, the strongest results first. */
export function MedicineTable({
  entries,
  findings,
  onOpen,
}: {
  entries: MedicineEntry[];
  findings: Finding[];
  onOpen: (finding: Finding) => void;
}) {
  return (
    <table className="medicine-table">
      <thead>
        <tr>
          <th>{t("Wirkstoff")}</th>
          <th>{t("Gen")}</th>
          <th>{t("Was das heißt")}</th>
        </tr>
      </thead>
      <tbody>
        {entries.flatMap((entry) =>
          entry.drugs.map((drug, i) => {
            const finding = findings.find((f) => f.id === entry.id);
            return (
              <tr key={`${entry.id}-${i}`} data-level={entry.level} className={finding ? "clickable" : undefined}
                onClick={finding ? () => onOpen(finding) : undefined}>
                <td><strong>{drugName(drug)}</strong></td>
                <td className="medicine-gene">{entry.gene}</td>
                <td><span className="level-chip" data-level={entry.level}>{levelLabels()[entry.level]}</span></td>
              </tr>
            );
          }),
        )}
      </tbody>
    </table>
  );
}

/** The pass as plain text: what the QR code holds. */
export function passText(entries: MedicineEntry[]) {
  const lines = entries
    .filter((e) => e.level !== "usual")
    .map((e) => `${e.gene}: ${levelLabels()[e.level]} – ${e.drugs.map(drugName).join("; ")}`);
  const usual = entries.filter((e) => e.level === "usual").map((e) => e.gene);
  return [
    `Roots Local · ${t("Medikamentenpass")}`,
    ...lines,
    usual.length ? `${t("Übliche Dosis")}: ${usual.join(", ")}` : "",
    t("Aus Verbraucher-Rohdaten, nicht im Labor bestätigt. Nur zur Information."),
  ]
    .filter(Boolean)
    .join("\n");
}

/** A scanned pass, shown on its own without any DNA data. */
export function ScannedPass({ text }: { text: string }) {
  const [title, ...rest] = text.split("\n");
  const note = rest.length > 1 ? rest[rest.length - 1] : undefined;
  const lines = note ? rest.slice(0, -1) : rest;
  return (
    <main className="scanned-pass">
      <h1>{title}</h1>
      <ul>
        {lines.map((line) => {
          const at = line.indexOf(": ");
          return at > 0 ? (
            <li key={line}><strong>{line.slice(0, at)}</strong><span>{line.slice(at + 2)}</span></li>
          ) : (
            <li key={line}><span>{line}</span></li>
          );
        })}
      </ul>
      {note && <p>{note}</p>}
      <p className="scanned-pass-foot">
        {t("Diese Seite hat nur gelesen, was im QR-Code steht. Nichts davon wurde ins Internet gesendet.")}{" "}
        <a href="/">Roots Local</a>
      </p>
    </main>
  );
}

/** A QR code for the text's address, made without network access. */
export function PassQr({ text }: { text: string }) {
  const [cells, setCells] = useState<boolean[][]>();
  useEffect(() => {
    let live = true;
    void qrRows(passUrl(text)).then((rows) => {
      if (live) setCells(rows.map((row) => [...row].map((bit) => bit === "1")));
    });
    return () => {
      live = false;
    };
  }, [text]);
  if (!cells) return <div className="pass-qr" aria-hidden="true" />;
  const n = cells.length;
  const path = cells.flatMap((row, y) => row.map((dark, x) => (dark ? `M${x + 2} ${y + 2}h1v1h-1z` : ""))).join("");
  return (
    <svg className="pass-qr" viewBox={`0 0 ${n + 4} ${n + 4}`} role="img" aria-label={t("QR-Code mit deinem Medikamentenpass")}
      shapeRendering="crispEdges">
      <rect width={n + 4} height={n + 4} fill="#fff" />
      <path d={path} fill="#17181c" />
    </svg>
  );
}
