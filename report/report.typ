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
#let plain-words(finding) = {
  let plain = if "plain" in finding { finding.plain } else { none }
  let m = meaning(finding)
  let rows = ()
  if plain != none { rows.push((tr("Worum es geht", "What this is about"), plain.about)) }
  if m != none { rows.push((tr("Was dein Ergebnis bedeutet", "What your result means"), m)) }
  if plain != none { rows.push((tr("Was du tun kannst", "What you can do"), plain.action)) }
  if rows.len() > 0 {
    block(breakable: false, width: 100%, fill: paper, radius: 6pt, inset: (x: 11pt, y: 10pt), above: 9pt, below: 9pt)[
      #text(size: 8.5pt, weight: "semibold", fill: theme)[#tr("In einfachen Worten", "In plain words")]
      #v(5pt, weak: true)
      #grid(columns: (40mm, 1fr), column-gutter: 3mm, row-gutter: 7pt,
        ..rows.map(r => (text(size: 9pt, weight: "medium", fill: secondary, r.at(0)), text(size: 9.5pt, r.at(1)))).flatten())
    ]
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
    #text(size: 12.5pt, weight: "semibold")[#finding.title]
    #if finding.conclusion != none [
      #v(4pt, weak: true)
      #text(size: 11pt, weight: "medium", fill: color.darken(15%))[#finding.conclusion]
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
    #let rows = (
      (tr("Evidenz", "Evidence"), finding.evidence),
      (tr("Studienpopulation", "Study population"), finding.population),
      (tr("Grenzen", "Limits"), finding.limits),
    )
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
      [#f.conclusion#if "meaning" in f and f.meaning != none [ \ #text(size: 8.5pt, fill: secondary, f.meaning)]#if f.confidence != none [ \ #text(size: 8pt, fill: secondary, confidence(f.confidence))]],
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
