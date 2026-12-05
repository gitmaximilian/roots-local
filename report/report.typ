#let report = json("report.json")
#let lang = report.options.language
#let tr(de, en) = if lang == "de" { de } else { en }
#let theme = rgb("#2456c9")
#let ink = rgb("#1b1f24")
#let secondary = rgb("#5a6472")
#let paper = rgb("#eef2fb")
#let panel = rgb("#f5f7fa")
#let hairline = rgb("#e1e5eb")
#let status-color = (personal: rgb("#1a7f43"), research: rgb("#9a5b00"), missing: rgb("#5b6675"))
#set document(title: "Roots Local · " + tr("DNA-Report", "DNA report"))
#set text(font: "IBM Plex Sans", lang: lang, size: 10pt, fill: ink)
#set par(leading: 0.72em, spacing: 1.1em, justify: false)
#set heading(numbering: none)
#show heading: set text(fill: ink)
#show heading.where(level: 1): it => {
  set text(size: 22pt, weight: "semibold")
  block(above: 0pt, below: 7mm, it.body)
}
#show heading.where(level: 2): it => {
  set text(size: 13pt, weight: "semibold")
  block(above: 8mm, below: 3mm, it.body)
}
#show link: set text(fill: theme)
#show raw: set text(font: "DejaVu Sans Mono", size: 0.9em)
#set page(
  paper: "a4", margin: (left: 22mm, right: 22mm, top: 22mm, bottom: 20mm),
  header: context if counter(page).get().first() > 1 {
    set text(size: 8pt, fill: secondary)
    grid(columns: (1fr, auto), align: (left, right), [Roots Local], tr("DNA-Report", "DNA report"))
  },
  footer: context if counter(page).get().first() > 1 {
    set text(size: 8pt, fill: secondary)
    grid(columns: (1fr, auto), align: (left, right),
      [#tr("Referenzkatalog", "Reference catalog") #report.catalog_version],
      [#counter(page).display() / #counter(page).final().first()])
  }
)
#let status(value) = (personal: tr("Ergebnis", "Result"), research: tr("Nur Studienhinweis", "Study hint only"), missing: tr("Ohne Ergebnis", "No result")).at(value)
#let confidence(value) = (high: tr("Hohe Sicherheit", "High confidence"), moderate: tr("Mittlere Sicherheit", "Moderate confidence"), low: tr("Geringe Sicherheit", "Low confidence")).at(value)
#let dot(color, size: 6pt) = box(baseline: -0.1em, circle(radius: size / 2, fill: color))
#let pill(value) = box(inset: (x: 6pt, y: 3pt), radius: 8pt, fill: status-color.at(value).lighten(88%),
  text(size: 8pt, weight: "medium", fill: status-color.at(value).darken(10%))[#dot(status-color.at(value), size: 5pt) #h(2pt) #status(value)])
#let box-stat(number, title) = block(width: 100%, inset: (top: 9pt), stroke: (top: 0.75pt + hairline))[
  #text(size: 20pt, weight: "semibold")[#number]
  #v(5pt, weak: true)
  #text(size: 8.5pt, fill: secondary)[#title]
]
#let caption(body) = text(size: 8.5pt, fill: secondary, body)
// What a result means in everyday words, with fallbacks by status.
#let is-clinical(f) = ("clinical" in f and f.clinical) or ("effect" in f and f.effect != none and f.effect.clinical)
#let meaning(finding) = if "meaning" in finding and finding.meaning != none {
  finding.meaning
} else if finding.status == "missing" {
  tr("Deine Datei enthält die nötigen Stellen nicht vollständig. Deshalb gibt es hier kein Ergebnis für dich.", "Your file does not fully contain the positions needed. That is why there is no result for you here.")
} else if is-clinical(finding) and not report.options.include_clinical {
  tr("Dieser medizinische Befund ist ausgeblendet. Du kannst ihn beim Export einschließen.", "This medical finding is hidden. You can include it when exporting.")
} else if finding.status == "research" and ("method" not in finding or finding.method != "score") {
  tr("Hier gibt es nur einen Hinweis aus Studien, kein persönliches Ergebnis. Er sagt über dich allein wenig aus.", "There is only a hint from studies here, not a personal result. On its own it says little about you.")
} else { none }
#let field(f, name) = if name in f { f.at(name) } else { none }
// The result in everyday words; the technical conclusion goes to the details.
#let headline(f) = if field(f, "headline") != none { f.headline } else { f.conclusion }
#let hidden-medical(f) = is-clinical(f) and not report.options.include_clinical
// The gene as a small label, unless the title already names it.
#let gene-tag(f) = {
  let g = field(f, "gene")
  if g != none and not g.split("/").any(part => f.title.contains(part)) {
    box(inset: (x: 4pt, y: 1.5pt), radius: 3pt, stroke: 0.5pt + hairline, baseline: 15%,
      text(size: 7.5pt, weight: "regular", style: "italic", fill: secondary, g))
  }
}
// 1300 → "1.300" in German, "1,300" in English.
#let thousands(n) = {
  let digits = str(n)
  let out = ""
  for (i, c) in digits.clusters().enumerate() {
    if i > 0 and calc.rem(digits.len() - i, 3) == 0 { out += tr(".", ",") }
    out += c
  }
  out
}
#let share-text(share) = if share >= 0.995 {
  tr("Fast alle Menschen europäischer Herkunft haben dasselbe Ergebnis wie du.", "Almost all people of European ancestry have the same result as you.")
} else if share >= 0.01 {
  let n = str(calc.round(share * 100))
  tr("Etwa " + n + " von 100 Menschen europäischer Herkunft haben dasselbe Ergebnis wie du.", "About " + n + " in 100 people of European ancestry have the same result as you.")
} else if share >= 0.0001 {
  let m = 1 / share
  let step = calc.pow(10, calc.max(0, calc.floor(calc.log(m, base: 10)) - 1))
  let n = thousands(int(calc.round(m / step) * step))
  tr("Etwa 1 von " + n + " Menschen europäischer Herkunft hat dasselbe Ergebnis wie du.", "About 1 in " + n + " people of European ancestry has the same result as you.")
} else {
  tr("Weniger als 1 von 10.000 Menschen europäischer Herkunft hat dasselbe Ergebnis wie du.", "Fewer than 1 in 10,000 people of European ancestry has the same result as you.")
}
#let percentile-text(score) = {
  let n = str(calc.round(score.percentile))
  let middle = score.z != none and calc.abs(score.z) < 0.5244
  tr("Von 100 Menschen der Studie haben etwa " + n + " einen niedrigeren Score als du. ", "Of 100 people in the study, about " + n + " have a lower score than you. ") + if middle {
    tr("Damit liegst du im Mittelfeld, wie die meisten Menschen.", "That puts you in the middle, like most people.")
  } else {
    tr("Das ist eine leichte Tendenz, keine Vorhersage: Die Gene erklären nur einen kleinen Teil der Unterschiede.", "This is a slight tendency, not a prediction: genes explain only a small part of the differences.")
  }
}
#let plain-words(finding) = {
  let plain = field(finding, "plain")
  let hidden = hidden-medical(finding)
  let score = field(finding, "score")
  let m = if score != none and score.percentile != none { percentile-text(score) } else { meaning(finding) }
  let numbers = ()
  if not hidden and finding.conclusion != none and field(finding, "share") != none { numbers.push(share-text(finding.share)) }
  if not hidden and plain != none and field(plain, "numbers") != none { numbers.push(plain.numbers) }
  let rows = ()
  if plain != none { rows.push((tr("Worum es geht", "What this is about"), plain.about)) }
  if m != none { rows.push((tr("Was das für dich bedeutet", "What it means for you"), text(weight: "medium", m))) }
  if numbers.len() > 0 { rows.push((tr("In Zahlen", "In numbers"), [#numbers.join(parbreak())#if not hidden and field(finding, "share") != none [ \ #text(size: 7.5pt, fill: secondary, tr("Häufigkeit aus gnomAD, Genome europäischer Herkunft.", "Frequency from gnomAD, genomes of European ancestry."))]])) }
  if plain != none and field(plain, "background") != none { rows.push((tr("Gut zu wissen", "Good to know"), plain.background)) }
  if plain != none {
    let tip = if not hidden { field(finding, "tip") } else { none }
    rows.push((tr("Was du tun kannst", "What you can do"), [#if tip != none [#text(weight: "semibold", tip) \ ]#plain.action]))
  }
  if rows.len() > 0 {
    set par(spacing: 0.6em)
    block(breakable: true, width: 100%, fill: paper, radius: 6pt, inset: (x: 11pt, y: 10pt), above: 9pt, below: 9pt,
      grid(columns: (30mm, 1fr), column-gutter: 4mm, row-gutter: 8pt,
        ..rows.map(r => (text(size: 8.5pt, weight: "semibold", fill: theme, r.at(0)), text(size: 9.5pt, r.at(1)))).flatten()))
  }
}
#let details(..pairs) = grid(columns: (29mm, 1fr), column-gutter: 4mm, row-gutter: 5pt,
  ..pairs.pos().map(r => (caption(r.at(0)), text(size: 8.5pt, r.at(1)))).flatten())
#let card(finding) = {
  let color = status-color.at(finding.status)
  block(breakable: true, width: 100%, above: 6mm, below: 6mm, inset: (left: 12pt, y: 2pt), stroke: (left: 2pt + color))[
    #pill(finding.status)
    #if finding.confidence != none [ #h(4pt) #caption(confidence(finding.confidence)) ]
    #v(6pt, weak: true)
    #text(size: 12.5pt, weight: "semibold")[#finding.title #gene-tag(finding)]
    #if finding.conclusion != none [
      #v(4pt, weak: true)
      #text(size: 11.5pt, weight: "semibold", fill: color.darken(15%))[#headline(finding)]
    ]
    #plain-words(finding)
    #if "score" in finding and finding.score.percentile != none [
      #let p = finding.score.percentile
      // A coarse range instead of a point: the score is a low-confidence estimate.
      #let bands = ((0, 10), (10, 30), (30, 70), (70, 90), (90, 100))
      #let band = bands.position(b => p < b.at(1) or b.at(1) == 100)
      #let range = bands.at(band)
      #let labels = (
        tr("untere 10 %", "bottom 10%"),
        tr("10–30 %", "10–30%"),
        tr("mittlerer Bereich, 30–70 %", "middle range, 30–70%"),
        tr("70–90 %", "70–90%"),
        tr("obere 10 %", "top 10%"),
      )
      #box(width: 55%, height: 6pt, radius: 3pt, fill: panel, stroke: 0.5pt + hairline, place(dx: range.at(0) * 1%, rect(width: (range.at(1) - range.at(0)) * 1%, height: 6pt, radius: 3pt, fill: theme)))
      #h(0.6em) #caption([#tr("Geschätzter Bereich", "Estimated range"): #labels.at(band)])
      #v(6pt, weak: true)
    ]
    #text(size: 9pt, fill: secondary)[#finding.summary #finding.message]
    #v(7pt, weak: true)
    #let rows = ()
    #if finding.conclusion != none and field(finding, "headline") != none {
      rows.push((tr("Fachlicher Befund", "Technical finding"), finding.conclusion))
    }
    #{
      rows += (
        (tr("Evidenz", "Evidence"), finding.evidence),
        (tr("Studienpopulation", "Study population"), finding.population),
        (tr("Grenzen", "Limits"), finding.limits),
      )
    }
    #if "score" in finding and finding.score.percentile != none {
      rows.push((tr("Abdeckung", "Coverage"), [#finding.score.matched / #finding.score.total #tr("Genorte des Scores in der Datei", "of the score's loci in the file"), GWAS Catalog #finding.score.release]))
    }
    #if "study" in finding {
      rows.push((tr("Merkmal in der Studie", "Reported trait"), finding.study.reported_trait))
      rows.push((tr("Signifikanz", "Significance"), [p = #finding.study.p_value]))
      if finding.study.effect != "" {
        rows.push((tr("Berichteter Effekt", "Reported effect"), [#finding.study.effect #finding.study.effect_context]))
      }
    }
    #if finding.checks.len() > 0 {
      rows.push((tr("Marker", "Markers"), finding.checks.map(check => [#raw(check.id) #check.gene#if check.coordinate != none [, #check.coordinate]: #check.status#if check.call != none [ #h(2pt) #raw(check.call)]]).join(linebreak())))
    }
    #rows.push((tr("Quellen", "Sources"), finding.sources.map(source => link(source.at(1), source.at(0))).join(linebreak())))
    #details(..rows)
  ]
}

#let mark(size) = box(width: size, height: size, {
  place(rect(width: size, height: size, radius: size * 0.23, fill: theme))
  place(dx: size * 0.26, dy: size * 0.26, circle(radius: size * 0.24, stroke: size * 0.08 + white))
  place(dx: size * 0.48, dy: size * 0.48, circle(radius: size * 0.08, fill: white))
})
// GRCh37 chromosome lengths in Mb; the cover motif marks personal findings.
#let chromosome-sizes = (("1", 249.25), ("2", 243.2), ("3", 198.02), ("4", 191.15), ("5", 180.92), ("6", 171.12), ("7", 159.14), ("8", 146.36), ("9", 141.21), ("10", 135.53), ("11", 135.01), ("12", 133.85), ("13", 115.17), ("14", 107.35), ("15", 102.53), ("16", 90.35), ("17", 81.2), ("18", 78.08), ("19", 59.13), ("20", 63.03), ("21", 48.13), ("22", 51.3), ("X", 155.27), ("Y", 59.37))
#let karyogram(height) = {
  let longest = 249.25
  let marks = ()
  for finding in report.findings.filter(f => f.status == "personal") {
    for check in finding.checks {
      if check.coordinate != none {
        let parts = check.coordinate.split(":")
        marks.push((parts.at(0), float(parts.at(1)) / 1000000))
      }
    }
  }
  grid(columns: chromosome-sizes.len(), column-gutter: 2.6mm, ..chromosome-sizes.map(entry => {
    let (name, length) = entry
    stack(spacing: 1.6mm,
      box(width: 3.2mm, height: height, {
        place(top, rect(width: 3.2mm, height: height * length / longest, radius: 1.6mm, fill: rgb("#e3e8f0")))
        for m in marks.filter(m => m.at(0) == name) {
          place(top + left, dx: -0.7mm, dy: height * m.at(1) / longest - 0.35mm, rect(width: 4.6mm, height: 0.7mm, radius: 0.35mm, fill: theme))
        }
      }),
      align(center, text(size: 6pt, fill: secondary, name)))
  }))
}

#grid(columns: (auto, 1fr), column-gutter: 3mm, align: horizon,
  mark(8mm),
  text(size: 11pt, weight: "semibold")[Roots Local])
#v(1fr)
#text(size: 40pt, weight: "bold", tracking: -0.02em)[#tr("Dein DNA-Report", "Your DNA report")]
#v(3mm)
#text(size: 15pt, weight: "medium")[#tr("Deine DNA. Dein Gerät.", "Your DNA. Your device.")]
#v(1.5mm)
#text(size: 11pt, fill: secondary)[#tr("Jeder Befund in einfachen Worten: was er bedeutet und was du tun kannst.", "Every finding in plain words: what it means and what you can do.")]
#v(12mm)
#karyogram(36mm)
#v(2mm)
#caption(tr("Markiert sind die Stellen, an denen deine Datei ein Ergebnis liefert.", "Marks show the positions where your file gives a result."))
#v(1fr)
#if report.options.name != none { text(size: 15pt, weight: "medium", report.options.name); v(3mm) }
#if report.example { box(fill: paper, inset: (x: 7pt, y: 4pt), radius: 4pt, text(size: 9pt)[#tr("Synthetisches Profil", "Synthetic profile")]); v(3mm) }
#grid(columns: (1fr, 1fr, 1fr), column-gutter: 6mm,
  box-stat(report.personal, tr("Ergebnisse", "Results")),
  box-stat(report.research, tr("Nur Studienhinweise", "Study hints only")),
  box-stat(report.summary.rows, tr("Genotypzeilen", "Genotype rows"))
)
#v(8mm)
#caption([#tr("Genotyp-Rohdaten", "Genotype raw data")#(if report.summary.source != none [, #report.summary.source]), #report.summary.format, #tr("Referenzgenom", "reference genome") #(if report.summary.build == none { tr("unbekannt", "unknown") } else { report.summary.build })#(if report.summary.assumed_build [ (#tr("vom Nutzer bestätigt", "confirmed by the user"))]) \
  Roots Local #report.version, #tr("Referenzkatalog", "reference catalog") #report.catalog_version. #tr("Erstellt auf deinem Gerät, ohne Upload.", "Made on your device, without upload.")])
#pagebreak()

#heading(level: 1, [#tr("Deine Empfehlungen", "Your recommendations")])
#let areas = (
  ("medicines", tr("Medikamente", "Medicines")),
  ("prevention", tr("Vorsorge", "Prevention")),
  ("nutrition", tr("Ernährung", "Nutrition")),
  ("everyday", tr("Alltag und Sport", "Everyday life and sport")),
)
#let advised = report.findings.filter(f => f.conclusion != none and field(f, "tip") != none and field(f, "area") != none)
#if advised.len() == 0 [
  #if report.options.include_clinical [
    #tr("Aus deinen Ergebnissen folgt nichts, was du anders machen solltest. Die Erklärungen zu jedem Befund stehen in den Kapiteln.", "Nothing in your results calls for you to do anything differently. Each finding is explained in its chapter.")
  ] else [
    #tr("Aus deinen Ergebnissen ohne medizinische Befunde folgt nichts, was du anders machen solltest. Die Erklärungen zu jedem Befund stehen in den Kapiteln.", "Nothing in your results without medical findings calls for you to do anything differently. Each finding is explained in its chapter.")
  ]
] else [
  #text(fill: secondary)[#tr("Was du aus deinen Ergebnissen machen kannst. Jede Empfehlung gilt für dein Ergebnis, nicht für alle Menschen.", "What you can do with your results. Each recommendation applies to your result, not to everyone.")]
  #for (key, area-name) in areas {
    let items = advised.filter(f => f.area == key)
    if items.len() > 0 {
      heading(level: 2, area-name)
      for f in items {
        block(breakable: false, width: 100%, inset: (left: 10pt, y: 3pt), stroke: (left: 2pt + theme), below: 4mm)[
          #text(size: 8.5pt, weight: "semibold", fill: secondary)[#link(label("finding-" + f.id), text(fill: secondary, f.title)) · #headline(f)]
          #v(3pt, weak: true)
          #text(size: 10pt, f.tip)
        ]
      }
    }
  }
]
#if not report.options.include_clinical [
  #v(2mm)
  #caption(tr("Empfehlungen zu medizinischen Befunden sind ausgeblendet. Sie lassen sich beim Export einschließen.", "Recommendations for medical findings are hidden. You can include them when exporting."))
]
#v(4mm)
#caption(tr("Roots Local ersetzt keine ärztliche Beratung. Medizinische Ergebnisse aus Verbraucherdaten müssen im Labor bestätigt werden. Ändere oder setze Medikamente nie selbst ab.", "Roots Local does not replace medical advice. Medical results from consumer data must be confirmed in a lab. Never change or stop a medicine on your own."))
// A short recommendation page shares its page with the reading guide.
#if advised.len() > 4 { pagebreak(weak: true) } else { v(12mm) }

#heading(level: 1, [#tr("So liest du deine Ergebnisse", "How to read your results")])
#tr("Jeder Befund beginnt mit deinem Ergebnis in einem Satz. Darunter steht, worum es geht, was es für dich bedeutet, wie häufig es ist, was gut zu wissen ist und was du tun kannst. Fachbegriffe, Marker und Quellen stehen darunter in den Details.", "Every finding starts with your result in one sentence. Below it you find what it is about, what it means for you, how common it is, what is good to know and what you can do. Technical terms, markers and sources follow in the details.")
#v(4mm)
#grid(columns: (34mm, 1fr), column-gutter: 5mm, row-gutter: 9pt,
  ..(
    (tr("Gen", "Gene"), tr("Ein Abschnitt der DNA mit der Bauanleitung für ein Eiweiß, etwa ein Enzym. Jeder Mensch hat rund 20.000 Gene.", "A stretch of DNA with the instructions for a protein, such as an enzyme. Every person has about 20,000 genes.")),
    (tr("Variante", "Variant"), tr("Eine Stelle, an der sich Menschen in ihrer DNA unterscheiden. Die meisten Varianten sind häufig und harmlos.", "A place where people's DNA differs. Most variants are common and harmless.")),
    (tr("Zwei Kopien", "Two copies"), tr("Du hast jedes Gen zweimal, eine Kopie von der Mutter und eine vom Vater. Deshalb kannst du eine Variante null-, ein- oder zweimal haben.", "You have every gene twice, one copy from your mother and one from your father. That is why you can carry a variant zero, one or two times.")),
    (tr("Genotyp", "Genotype"), tr("Die zwei Buchstaben an einer Stelle deiner DNA, je einer von jedem Elternteil, zum Beispiel AG.", "The two letters at one place in your DNA, one from each parent, for example AG.")),
    (tr("Score", "Score"), tr("Ein Score zählt viele kleine Erbanlagen zusammen. Jede einzelne wirkt winzig, zusammen zeigen sie eine grobe Tendenz.", "A score adds up many small inherited factors. Each one has a tiny effect; together they show a rough tendency.")),
    (tr("Perzentil", "Percentile"), tr("Ein Perzentil von 80 heißt: Von 100 Menschen der Studie haben etwa 80 einen niedrigeren Score als du. 50 ist genau die Mitte.", "A percentile of 80 means: of 100 people in the study, about 80 have a lower score than you. 50 is exactly the middle.")),
    (tr("Relatives Risiko", "Relative risk"), tr("Um wie viel ein Risiko steigt, verglichen mit Menschen ohne die Variante. 2-fach heißt doppelt so häufig, sagt aber nicht, wie häufig.", "How much a risk rises compared with people without the variant. Twofold means twice as common, but not how common.")),
    (tr("Absolutes Risiko", "Absolute risk"), tr("Wie viele von 100 Menschen es tatsächlich trifft. Erst diese Zahl zeigt, ob ein Risiko groß oder klein ist.", "How many in 100 people are actually affected. Only this number shows whether a risk is large or small.")),
    (tr("Sicherheit", "Confidence"), tr("Wie gut die Regel hinter einem Befund belegt ist, nicht wie wahrscheinlich etwas bei dir eintritt.", "How well the rule behind a finding is supported, not how likely something is to happen to you.")),
  ).map(r => (text(weight: "semibold", r.at(0)), r.at(1))).flatten()
)
#v(5mm)
#block(fill: paper, radius: 6pt, inset: 11pt, width: 100%)[
  #tr("Gene sind selten das Schicksal. Bei den meisten Merkmalen zählen Lebensstil, Umwelt und Zufall mehr als einzelne Varianten. Ein Beispiel: Erhöht eine Variante ein Risiko von 2 auf 4 von 100 Menschen, ist das relativ eine Verdoppelung, absolut aber nur 2 von 100 mehr.", "Genes are rarely destiny. For most traits, lifestyle, environment and chance matter more than single variants. An example: if a variant raises a risk from 2 to 4 in 100 people, that doubles it in relative terms, but in absolute terms it is only 2 more in 100.")
]
#pagebreak(weak: true)

#heading(level: 1, [#tr("Auf einen Blick", "At a glance")])
#let concluded = report.findings.filter(f => f.conclusion != none)
#if concluded.len() == 0 [
  #tr("Für diese Datei liegen noch keine Schlussfolgerungen vor.", "There are no conclusions for this file yet.")
] else [
  #text(fill: secondary)[#tr("Jede Zeile sagt kurz, was ein Befund für dich bedeutet. Erklärungen, Tipps und Quellen stehen im jeweiligen Kapitel.", "Each row says briefly what a finding means for you. Explanations, tips and sources are in the chapter for each finding.")]
  #v(4mm)
  #table(columns: (36%, 1fr), stroke: (x, y) => if y > 0 { (top: 0.5pt + hairline) }, inset: (x: 0pt, y: 7pt), column-gutter: 5mm,
    caption(tr("Befund", "Finding")),
    caption(tr("Was es für dich bedeutet", "What it means for you")),
    ..concluded.map(f => (
      [#dot(status-color.at(f.status)) #h(4pt) #link(label("finding-" + f.id), text(fill: ink, weight: "medium", f.title))],
      [#text(weight: "medium", headline(f))#if "meaning" in f and f.meaning != none [ \ #text(size: 8.5pt, fill: secondary, f.meaning)]#if f.confidence != none [ \ #text(size: 8pt, fill: secondary, confidence(f.confidence))]],
    )).flatten())
  #if not report.options.include_clinical [
    #v(2mm)
    #caption(tr("Medizinische Befunde zu Medikamenten und Erkrankungsrisiken sind ausgeblendet. Sie lassen sich beim Export einschließen.", "Medical findings about medicines and disease risk are hidden. You can include them when exporting."))
  ]
]
#pagebreak(weak: true)

#outline(title: [#tr("Inhalt", "Contents")], depth: 1, indent: auto)
#if not report.options.short [
  #pagebreak(weak: true)
  #outline(title: [#tr("Unterkapitel", "Sections")], depth: 2, indent: auto)
]
#pagebreak(weak: true)

#heading(level: 1, [#tr("Datenübersicht", "Data overview")])
#grid(columns: (1fr, 1fr, 1fr), gutter: 7pt,
  box-stat(report.missing, tr("Themen ohne Ergebnis", "Topics without a result")),
  box-stat(report.summary.no_call, tr("Zeilen ohne Genotyp", "Rows without a genotype")),
  box-stat(report.summary.conflicts, tr("Widersprüchliche Positionen", "Conflicting positions"))
)

#v(5mm)
#tr("Der Bericht wertet die importierten Positionen anhand des dokumentierten Referenzkatalogs aus. Die Quellen sind bei den Befunden verlinkt.", "The report evaluates imported positions using the documented reference catalog. Sources are linked alongside each finding.")

#if report.summary.build == none [
  #parbreak()
  #tr("Der Dateikopf nennt kein unterstütztes Referenzgenom. Merkmalsregeln bleiben für diesen Import offen.", "The file header does not identify a supported reference assembly. Trait interpretations remain unresolved for this import.")
]

#if report.gwas_total > 0 [
  #tr("GWAS-Katalog", "GWAS Catalog") · #report.findings.filter(f => "study" in f).len() #tr("passende Studienassoziationen von", "matching research associations out of") #report.gwas_total #tr("Katalogeinträgen.", "catalog entries.")
  #parbreak()
]
#let sex = report.summary.sex_check
#tr("Geschlechtschromosomen", "Sex chromosomes") · #(if sex.pattern == "xx" { tr("XX-Muster", "XX pattern") } else if sex.pattern == "xy" { tr("XY-Muster", "XY pattern") } else { tr("nicht bestimmbar", "undetermined") }) · #sex.x_heterozygous / #sex.x_called #tr("gemischterbige X-Positionen außerhalb der pseudoautosomalen Regionen", "heterozygous X positions outside the pseudoautosomal regions")
#parbreak()
#if report.summary.skipped > 0 [#report.summary.skipped #tr("ungültige Rohdatenzeilen wurden übersprungen.", "invalid rows were skipped.")]
#if report.summary.duplicates > 0 [#report.summary.duplicates #tr("zusätzliche Zeilen lagen an bereits erfassten Positionen.", "extra rows repeated previously recorded positions.")]
#if report.family != none [
  #heading(level: 2, [#tr("Familiendatei", "Family DNA file")])
  #report.family.compared #tr("gemeinsam auswertbare autosomale Positionen.", "comparable autosomal positions.")
  #report.family.compatible #tr("mit mindestens einem geteilten Allel.", "with at least one shared allele.")
  #report.family.discordant #tr("ohne geteiltes Allel.", "without a shared allele.")
  #report.family.identical #tr("mit identischem Genotyp.", "with identical genotypes.")
  #if report.family.kinship != none [
    #parbreak()
    #tr("KING-Koeffizient (Forschungswert)", "KING coefficient (research use)") #str(calc.round(report.family.kinship, digits: 4)) · #report.family.kinship_markers #tr("geprüfte Marker", "markers checked"). #link("https://doi.org/10.1093/bioinformatics/btq559", [#tr("Methode", "Method")]).
    #parbreak()
  ]
  #tr("Dieser Vergleich ist keine Verwandtschaftsbestimmung.", "This comparison on its own cannot determine a family relationship.")
]
#if report.trio != none [
  #heading(level: 2, [#tr("Abgleich zweier Elterndateien", "Two-parent comparison")])
  #report.trio.compared #tr("gemeinsam geprüfte autosomale Marker.", "shared autosomal markers checked.")
  #report.trio.phased_heterozygous #tr("heterozygote Marker mit eindeutiger Zuordnung.", "heterozygous markers with a unique assignment.")
  #report.trio.ambiguous #tr("mehrdeutige Zuordnungen.", "ambiguous assignments.")
  #report.trio.homozygous #tr("kompatible homozygote Marker.", "compatible homozygous markers.")
  #report.trio.inconsistent #tr("unvereinbare Genotypen.", "inconsistent genotypes.")
  #tr("Die Auswertung prüft einzelne Positionen und setzt die angegebenen Elternrollen voraus.", "The comparison evaluates single positions and assumes the supplied parent roles.")
  #if report.options.include_calls and report.trio.assignments.len() > 0 [
    #parbreak()
    *#tr("Allelzuordnung für Katalogmarker", "Allele assignments at catalog markers")*
    #block(breakable: true, table(
      columns: (1fr, 1fr, 1fr, 1fr),
      table.header([Marker], [Position], [#tr("Erster Elternteil", "First parent")], [#tr("Zweiter Elternteil", "Second parent")]),
      ..report.trio.assignments.map(row => (row.marker, [#row.chromosome:#row.position], row.first, row.second)).flatten()
    ))
  ]
]
#if report.sequence != none [
  #heading(level: 2, [#tr("Sequenzierdaten", "Sequencing data")])
  #report.sequence.build · #report.sequence.reads #tr("untersuchte Reads.", "reads examined.") #report.sequence.targets.filter(target => target.depth > 0).len() / #report.sequence.targets.len() #tr("Marker mit Basen nach Qualitätsfilter.", "markers with bases passing quality filters.")
  #parbreak()
  #tr("Die Lesetiefe bezieht sich auf die ausgewählten Positionen. Sie liefert hier keine Genotypen.", "Read depth is reported for the selected positions. The analysis does not call genotypes.")
  #for target in report.sequence.targets [
    #caption([#target.id · #target.coordinate · #target.depth #tr("qualifizierte Basen", "bases passing quality filters")])
    #if report.options.include_calls [
      #caption([A #target.bases.at(0) · C #target.bases.at(1) · G #target.bases.at(2) · T #target.bases.at(3)])
    ]
    #linebreak()
  ]
]

#for chapter in report.chapters {
  let chapter-findings = report.findings.filter(f => f.section.split(".").first() == chapter.id)
  let has-import = (chapter.id == "01" and (report.external.origins.len() > 0 or report.maternal_lineage != none)) or (chapter.id == "02" and report.external.matches.len() + report.external.segments.len() > 0)
  if not report.options.short or has-import or (chapter.id == "14" and (report.scores.len() > 0 or report.clinical != none)) or chapter-findings.any(f => f.status != "missing") {
    if not report.options.short { pagebreak(weak: true) }
    heading(level: 1, [#text(fill: secondary, weight: "regular")[#chapter.id ·] #chapter.title])
    if chapter.id == "01" and report.external.origins.len() > 0 {
      heading(level: 2, tr("Übernommene Herkunftsangaben", "Imported ancestry results"))
      for origin in report.external.origins {
        [#origin.label#if origin.percent != none [ · #origin.percent %] \
        ]
      }
    }
    if chapter.id == "02" and (report.external.matches.len() + report.external.segments.len() > 0) {
      heading(level: 2, tr("Importierte Begleitdaten", "Imported companion data"))
      for person in report.external.matches {
        [#person.name · #person.cm cM#if person.relationship != none [ · #person.relationship] \
        ]
      }
      for segment in report.external.segments {
        [#segment.name · #segment.chromosome:#segment.start–#segment.end · #segment.cm cM \
        ]
      }
    }
    for section in chapter.sections {
      let own = chapter-findings.filter(f => f.section == section.id and (not report.options.short or f.status != "missing"))
      let cross = report.findings.filter(f => section.id in f.cross and (not report.options.short or f.status != "missing"))
      let has-clinvar = section.id == "14.1" and report.clinical != none
      let has-scores = section.id == "14.4" and report.scores.len() > 0
      let has-maternal = section.id == "01.3" and report.maternal_lineage != none
      if not report.options.short or own.len() > 0 or has-clinvar or has-scores or has-maternal {
        heading(level: 2, [#text(fill: secondary, weight: "regular")[#section.id ·] #section.title])
        if not report.options.short { caption(section.scope); parbreak() }
        if has-maternal {
          let result = report.maternal_lineage
          [
            *#tr("Importiertes mtDNA-Ergebnis", "Imported mtDNA result")* · Haplogrep #result.tool_version · #result.tree \
            #result.covered_positions / 16569 #tr("Positionen im angegebenen Bereich", "positions in the reported range") \
            #result.warnings #if result.warnings == 1 { tr("Warnung", "warning") } else { tr("Warnungen", "warnings") } · #result.errors #if result.errors == 1 { tr("Fehler bei der Qualitätsprüfung", "quality control error") } else { tr("Fehler bei der Qualitätsprüfung", "quality control errors") } \
            #if result.errors > 0 [
              #tr("Haplogrep meldet Fehler. Die Zuordnung bleibt offen.", "Haplogrep reported errors. The assignment remains unresolved.") \
            ]
            #for hit in result.candidates [
              *#hit.haplogroup* · #str(calc.round(hit.quality * 100, digits: 2)) % #tr("Übereinstimmung", "tree match score") \
            ]
            #link("https://doi.org/10.1093/nar/gkad284", [Haplogrep 3])
          ]
          parbreak()
        }
        if has-clinvar {
          [*ClinVar* · #report.clinical.release · #report.clinical.build · #report.clinical.variants.len() #tr("passende Einträge", "matching records")]
          parbreak()
          [#tr("Treffer aus Verbrauchertests benötigen eine unabhängige Bestätigung. Fehlende Treffer erlauben keine Aussage über Erkrankungsrisiken.", "Matches from consumer DNA data require independent confirmation. An empty result gives no information about disease risk.")]
          parbreak()
          for variant in report.clinical.variants [
            *#variant.marker* · #variant.chromosome:#variant.position · #link("https://www.ncbi.nlm.nih.gov/clinvar/variation/" + str(variant.id) + "/", [ClinVar #variant.id]) \
            #variant.classifications · #variant.review_status
            #if report.options.include_calls [ · #variant.alternate × #variant.copies]
            #if variant.conditions != "" [\ #variant.conditions]
            #if variant.conflicting_classifications != "" [\ #variant.conflicting_classifications]
            #parbreak()
          ]
          if report.clinical.gene_validity != none [
            *#tr("ClinGen-Gen-Krankheits-Evidenz", "ClinGen gene–disease validity")* · #report.clinical.gene_validity.date
            #parbreak()
            #tr("ClinGen beurteilt den Zusammenhang zwischen Gen und Erkrankung.", "ClinGen evaluates the evidence linking a gene to a disease.")
            #parbreak()
            #for entry in report.clinical.gene_validity.records [
              #entry.gene (#entry.hgnc) · #entry.disease (#entry.mondo) · #entry.inheritance · #entry.classification ·
              #link(entry.evidence_url, [ClinGen]) \
            ]
          ]
        }
        if has-scores {
          for score in report.scores [
            *#score.title* · #score.id \
            #score.matched / #score.total #tr("Modellpositionen.", "model positions.")
            #if score.raw != none [#tr("Rohscore", "Raw score") #str(calc.round(score.raw, digits: 5)).] else [#tr("Kein Rohscore bei unvollständiger Abdeckung.", "A raw score requires complete coverage.")]
            #tr("Studienpopulation", "Study population") · #score.population. #link(score.source, [#tr("Quelle", "Source")]). \
            #tr("Forschungswert ohne Perzentil oder persönliche Erkrankungswahrscheinlichkeit.", "Research score without a percentile or individual disease risk estimate.")
            #parbreak()
          ]
        }
        if own.len() == 0 and cross.len() == 0 and not report.options.short and not has-clinvar and not has-scores and not has-maternal {
          if section.id == "03.1" {
            [#report.summary.rows #tr("Zeilen aus", "rows from") #report.summary.format · #tr("Referenzgenom", "Reference genome") #(if report.summary.build == none { tr("unbekannt", "unknown") } else { report.summary.build }).]
          } else if section.id == "03.4" {
            link(label("method"), [#tr("Siehe Methodik und Abdeckung.", "See methods and coverage.")])
          } else {
            caption([#tr("Der aktuelle Katalog enthält hier keine anwendbare Auswertungsregel.", "The active catalog has no applicable rule for this section.")])
          }
        }
        for finding in own {
          [#card(finding) #label("finding-" + finding.id)]
        }
        for finding in cross {
          caption(link(label("finding-" + finding.id), [#tr("Siehe", "See") #finding.title]))
        }
      }
    }
  }
}

#pagebreak(weak: true)
#heading(level: 1, [#tr("Methodik & Abdeckung", "Methods & coverage")]) <method>
#if report.provenance != none [#tr("Referenzkatalog", "Reference catalog") · #report.provenance.origin · #report.provenance.license. #parbreak()]
- #tr("Analysiert werden nur die im Referenzkatalog beschriebenen Positionen. Zuordnung anhand von Referenzbuild, Chromosom, Koordinate und unterstützten Allelen.", "The analysis covers positions documented in the active catalog. Rules match on assembly, chromosome, position, and supported alleles.")
- #tr("Fehlende und widersprüchliche Positionen bleiben offen. Die Messmethode einzelner Genotypen ist ohne entsprechende Daten im Export unbekannt.", "Missing or conflicting positions remain unresolved. The source of a genotype call is unknown unless the export provides it.")
- #tr("GWAS-Studienbezüge erscheinen für übereinstimmende rsIDs und Koordinaten. Der Abgleich berücksichtigt keine Effektallele. Der Bericht weist fehlende Marker bei den kuratierten Einzelregeln aus.", "GWAS associations require matching rsIDs and positions. The match does not consider effect alleles. The report identifies missing markers for curated rules.")
- #tr("Studienhinweise beschreiben veröffentlichte Zusammenhänge. Medizinisch relevante Consumer-Befunde benötigen klinische Bestätigung.", "Study hints summarize published findings. Clinically relevant consumer findings require clinical confirmation.")
- #tr("Bei ausgeschalteter Genotypanzeige bleiben Aussagen im Report erhalten. Sie können indirekt Hinweise auf Varianten enthalten.", "Hiding explicit genotypes preserves the report's conclusions, which may indirectly identify variants.")

#if not report.options.short {
  heading(level: 2, tr("Erfasste Chromosomen", "Chromosomes in the input"))
  for (chromosome, count) in report.summary.chromosomes {
    caption([#chromosome · #count]); h(9pt)
  }
  parbreak()
  heading(level: 1, tr("Variantenregister", "Variant index"))
  for entry in report.variant_index {
    link(label("finding-" + entry.at(2)), [#entry.at(0) · #entry.at(1)])
    linebreak()
  }
}
