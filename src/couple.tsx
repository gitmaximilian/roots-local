import { Users } from "lucide-react";
import { formatNumber, t } from "./locale";
import type { Couple, CoupleKind } from "./types";

type Result = Couple["results"][number];

const names = () => ({
  "sickle-cell": t("Sichelzellkrankheit"),
  "alpha-1": t("Alpha-1-Antitrypsin-Mangel"),
  haemochromatosis: t("Erbliche Eisenüberladung"),
  bche: t("Lange Wirkung bestimmter Narkosemittel"),
});

const kinds = (): Record<CoupleKind, string> => ({
  severe: t("betroffen"),
  mild: t("leicht betroffen"),
  situational: t("nur bei Narkose wichtig"),
  carrier: t("Anlageträger"),
  none: t("keine Variante"),
});

const copyName = (copy: string) => (copy === "BCHE atypisch" ? t("BCHE atypisch") : copy || t("üblich"));

/** Two gene copies per parent on the axes, the four equally likely children in the cells. */
function Square({ result }: { result: Result }) {
  const a = result.first!;
  const b = result.second!;
  const kindOf = (x: string, y: string): CoupleKind => {
    const pair = [x, y].sort((p, q) => (p === "" ? 1 : 0) - (q === "" ? 1 : 0) || (p < q ? -1 : p > q ? 1 : 0));
    return result.outcomes.find((o) => o.copies[0] === pair[0] && o.copies[1] === pair[1])?.kind ?? "none";
  };
  return (
    <table className="punnett">
      <caption className="sr-only">{t("Mögliche Kinder")}</caption>
      <thead>
        <tr>
          <td className="corner">
            <span>{t("Partner")} →</span>
            <span>{t("Du")} ↓</span>
          </td>
          {b.map((y, j) => (
            <th key={j} scope="col" className={y ? "variant" : ""}>{copyName(y)}</th>
          ))}
        </tr>
      </thead>
      <tbody>
        {a.map((x, i) => (
          <tr key={i}>
            <th scope="row" className={x ? "variant" : ""}>{copyName(x)}</th>
            {b.map((y, j) => {
              const kind = kindOf(x, y);
              return (
                <td key={j} data-kind={kind}>
                  <span>{kinds()[kind]}</span>
                </td>
              );
            })}
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function sentence(result: Result) {
  const percent = (value: number) => `${formatNumber(Math.round(value * 100))} %`;
  const carrier = result.outcomes.filter((o) => o.kind === "carrier").reduce((s, o) => s + o.chance, 0);
  if (result.affected > 0)
    return t("Jedes Kind hätte eine Chance von {p}, betroffen zu sein.").replace("{p}", percent(result.affected));
  if (carrier > 0)
    return t("Ein Kind kann die Anlage tragen ({p}), wäre aber nicht betroffen.").replace("{p}", percent(carrier));
  return t("Keiner von euch trägt eine der geprüften Varianten.");
}

/** What two people could pass on together, for the conditions the chip reads directly. */
export function CouplePanel({
  couple,
  example,
  busy,
  onOpen,
  onExample,
}: {
  couple: Couple | null;
  example: boolean;
  busy: boolean;
  onOpen: () => void;
  onExample: () => void;
}) {
  const results = couple?.results ?? [];
  const shown = results.filter(
    (r) => r.first && r.second && (r.first.some(Boolean) || r.second.some(Boolean)),
  );
  const clear = results.filter((r) => r.first && r.second && !shown.includes(r));
  const unread = results.filter((r) => !r.first || !r.second);
  return (
    <section className="couple" aria-labelledby="couple-heading">
      <header>
        <Users size={22} aria-hidden="true" />
        <div>
          <h2 id="couple-heading">{t("Paar-Check")}</h2>
          <p className="muted">
            {t("Wenn ihr ein Kind möchtet: Was könntet ihr gemeinsam weitergeben? Geprüft werden vier gut untersuchte Anlagen, die ein Chip direkt liest.")}
          </p>
        </div>
      </header>
      {!couple ? (
        <div className="actions">
          <button className="button secondary" disabled={busy} onClick={onOpen}>
            {t("Datei der Partnerin oder des Partners öffnen")}
          </button>
          {example && (
            <button className="button secondary" disabled={busy} onClick={onExample}>
              {t("Beispielpartner laden")}
            </button>
          )}
        </div>
      ) : (
        <>
          <div className="couple-grid">
            {shown.map((r) => (
              <article key={r.id} className="couple-card" data-risk={r.affected > 0 ? "yes" : "no"}>
                <h3>{names()[r.id]}</h3>
                <p>{sentence(r)}</p>
                <Square result={r} />
              </article>
            ))}
          </div>
          {clear.length > 0 && (
            <p>
              {t("Keine Variante bei euch beiden:")} {clear.map((r) => names()[r.id]).join(", ")}.
            </p>
          )}
          {unread.length > 0 && (
            <p className="muted">
              {t("Nicht in beiden Dateien lesbar:")} {unread.map((r) => names()[r.id]).join(", ")}.
            </p>
          )}
          <p className="muted">
            {t("Jedes Feld ist ein mögliches Kind mit gleicher Chance. Ein Chip kann Varianten falsch lesen, und viele andere Anlagen sind nicht geprüft. Vor einer Entscheidung hilft eine genetische Beratung mit Labortest.")}
          </p>
          <button className="text-button" disabled={busy} onClick={onOpen}>
            {t("Andere Partnerdatei öffnen")}
          </button>
        </>
      )}
    </section>
  );
}
