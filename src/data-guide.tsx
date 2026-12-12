import { t } from "./locale";

type Text = Parameters<typeof t>[0];

/** Steps to download the raw data from each provider, in plain words. */
const PROVIDERS: { name: Text; file: Text; steps: Text[] }[] = [
  {
    name: "23andMe",
    file: "ZIP mit TXT",
    steps: [
      "Melde dich bei 23andMe an.",
      "Öffne oben rechts dein Profil und dann „Einstellungen“.",
      "Wähle unter „23andMe-Daten“ den Punkt „Rohdaten“ und fordere den Download an.",
      "Bestätige per E-Mail und lade die ZIP-Datei herunter, sobald sie bereit ist.",
    ],
  },
  {
    name: "AncestryDNA",
    file: "ZIP mit TXT",
    steps: [
      "Melde dich bei Ancestry an.",
      "Öffne „DNA“, dann deine DNA-Ergebnisse und dort „Einstellungen“.",
      "Wähle „DNA-Daten herunterladen“ und bestätige mit deinem Passwort.",
      "Öffne den Link in der E-Mail von Ancestry und lade die ZIP-Datei herunter.",
    ],
  },
  {
    name: "MyHeritage",
    file: "ZIP mit CSV",
    steps: [
      "Melde dich bei MyHeritage an.",
      "Öffne „DNA“ und dann „DNA-Kits verwalten“.",
      "Klicke bei deinem Kit auf die drei Punkte und wähle „Herunterladen“.",
      "Bestätige per E-Mail und lade die ZIP-Datei herunter.",
    ],
  },
  {
    name: "FamilyTreeDNA",
    file: "CSV",
    steps: [
      "Melde dich bei FamilyTreeDNA an.",
      "Öffne beim Family-Finder-Test den Bereich „Data Download“.",
      "Lade „Build 37 Raw Data Concatenated“ herunter.",
    ],
  },
  {
    name: "Living DNA",
    file: "ZIP mit TXT oder CSV",
    steps: [
      "Melde dich bei Living DNA an.",
      "Öffne dein Konto und den Bereich zum Herunterladen deiner Daten.",
      "Wähle die Rohdaten und lade die Datei herunter.",
    ],
  },
  {
    name: "Ganzgenom-Sequenzierung",
    file: "CRAM und FASTA",
    steps: [
      "Lade in deinem Konto beim Anbieter die CRAM-Datei herunter, wenn möglich mit der passenden .crai-Datei.",
      "Öffne die CRAM in Roots Local. Die App nennt dir dann das passende Referenzgenom (FASTA) zum Herunterladen.",
      "Öffne CRAM und FASTA zusammen, gern auch mit der Rohdatendatei deines Chips.",
    ],
  },
];

export function DataGuide() {
  return (
    <details className="data-guide">
      <summary>{t("So bekommst du deine Rohdaten")}</summary>
      <p>
        {t("Jeder DNA-Test bietet seine Messwerte als Datei zum Herunterladen an. Gesucht ist immer der Punkt „Rohdaten herunterladen“. Die Menüs ändern sich manchmal ein wenig.")}
      </p>
      <ul className="provider-list">
        {PROVIDERS.map((p) => (
          <li key={p.name}>
            <details>
              <summary>
                <b>{t(p.name)}</b>
                <span>{t(p.file)}</span>
              </summary>
              <ol>
                {p.steps.map((s) => (
                  <li key={s}>{t(s)}</li>
                ))}
              </ol>
            </details>
          </li>
        ))}
      </ul>
      <p className="muted">
        {t("Öffne die ZIP-Datei direkt, du musst sie nicht entpacken. Die Datei bleibt auf deinem Gerät.")}
      </p>
    </details>
  );
}
