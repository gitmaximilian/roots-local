// One page of medicine pass for information: what studies report about the drug-response variants in the file.
#let report = json("report.json")
#let lang = report.options.language
#let tr(de, en) = if lang == "de" { de } else { en }
#let theme = rgb("#1f3a8a")
#let ink = rgb("#17181c")
#let secondary = rgb("#555b6b")
#set document(title: "Roots Local · " + tr("Medikamentenpass", "Medicine pass"))
#set text(font: "Figtree", lang: lang, size: 10pt, fill: ink)
#set page(paper: "a4", margin: (x: 20mm, top: 20mm, bottom: 16mm))
#let confidence(value) = (high: tr("Gut belegt", "Well proven"), moderate: tr("Wahrscheinlich", "Likely"), low: tr("Nur ein Hinweis", "Just a hint")).at(value)
#let first-sentence(text) = text.split(". ").at(0).trim(".") + "."
#let medicines = report.findings.filter(f => f.section.starts-with("15.") and f.conclusion != none)
#let dense = medicines.len() > 6
#let gene(f) = if f.at("gene", default: none) != none { f.gene } else { f.checks.at(0).gene }

#text(size: 10pt, weight: "bold")[Roots Local]
#v(2mm)
#block(width: 100%, fill: rgb("#e2efff"), radius: 6mm, inset: (x: 8mm, y: 7mm))[#text(size: 28pt, weight: "extrabold", tracking: -0.02em, fill: rgb("#0d4fa3"))[#tr("Medikamentenpass", "Medicine pass")]]
#v(1mm)
#text(fill: secondary)[#tr("Studienwissen zu Genvarianten, die beeinflussen können, wie Medikamente wirken.", "What studies report about gene variants that can affect how medicines work.")]
#v(6mm)

#if medicines.len() == 0 [
  #tr("Für diese Datei liegen keine pharmakogenetischen Schlussfolgerungen vor.", "There are no drug-response conclusions for this file.")
] else [
  #block(fill: rgb("#fbefdc"), inset: 3.5mm, radius: 6pt, width: 100%)[
    #set text(size: 9.5pt)
    #strong(tr("Nur zur Information.", "For information only.")) #tr("Diese Seite ist kein medizinischer Befund und keine Empfehlung zu Medikamenten oder Dosen. Sie fasst zusammen, was Studien über einzelne Genvarianten berichten, die in deiner Rohdatei vorkommen.", "This page is not a medical result and not a recommendation about medicines or doses. It summarizes what studies report about individual gene variants found in your raw data file.")
  ]
  #v(if dense { 4mm } else { 6mm })
  #let levels = (
    strong: (tr("Vorher mit Ärztin oder Arzt sprechen", "Talk to your doctor first"), rgb("#b3261e"), rgb("#fbe9e7")),
    check: (tr("Dosis oder Wahl prüfen lassen", "Have the dose or choice checked"), rgb("#9a5b00"), rgb("#fbefdc")),
    unclear: (tr("Nicht eindeutig", "Not clear"), rgb("#5b6675"), rgb("#eef1f4")),
    usual: (tr("Übliche Dosis", "Usual dose"), rgb("#1a7f43"), rgb("#e3f3e9")),
  )
  #let chip(level) = {
    let (label, fg, bg) = levels.at(level)
    box(fill: bg, inset: (x: 2.2mm, y: 1.2mm), radius: 3pt, text(size: 8.5pt, weight: "semibold", fill: fg, label))
  }
  #if report.at("medicines", default: ()).len() > 0 [
    #text(size: 12pt, weight: "bold")[#tr("Wirkstoffe", "Medicines")]
    #v(1mm)
    #set text(size: if dense { 8.5pt } else { 9.5pt })
    #table(columns: (1fr, 18%, 34%), stroke: (x, y) => if y > 0 { (top: 0.5pt + rgb("#e3e5ee")) }, inset: (x: 0pt, y: if dense { 2.6pt } else { 4pt }), column-gutter: 4mm,
      table.header(
        text(size: 8pt, fill: secondary)[#tr("Wirkstoff", "Medicine")],
        text(size: 8pt, fill: secondary)[#tr("Gen", "Gene")],
        text(size: 8pt, fill: secondary)[#tr("Was das heißt", "What it means")],
      ),
      ..report.medicines.map(e => e.drugs.map(d => (
        text(weight: "medium", if lang == "de" { d.at(0) } else { d.at(1) }),
        text(fill: secondary, e.gene),
        chip(e.level),
      )).flatten()).flatten())
    #v(if dense { 3mm } else { 5mm })
  ]
  #text(size: 12pt, weight: "bold")[#tr("Gene", "Genes")]
  #v(1mm)
  #set text(size: if dense { 8.5pt } else { 10pt })
  #table(columns: (22%, 1fr, 13%), stroke: (x, y) => if y > 0 { (top: 0.5pt + rgb("#e3e5ee")) }, inset: (x: 0pt, y: if dense { 2.4pt } else { 4pt }), column-gutter: 4mm,
    table.header(
      text(size: 8pt, fill: secondary)[#tr("Gen", "Gene")],
      text(size: 8pt, fill: secondary)[#tr("Ergebnis", "Result")],
      text(size: 8pt, fill: secondary)[#tr("Sicherheit", "Confidence")],
    ),
    ..medicines.map(f => (
      [#text(weight: "semibold", gene(f)) #text(size: 7.5pt, fill: secondary, f.checks.map(c => c.id).join(", "))],
      text(weight: "medium", if f.at("headline", default: none) != none { f.headline } else { f.conclusion }),
      text(size: 8.5pt, confidence(f.confidence)),
    )).flatten())
]
#v(1fr)
#let qr = report.options.at("qr", default: none)
#if qr != none [
  #let n = qr.len()
  #let size = 26mm
  #let cell = size / n
  #block(width: 100%, fill: rgb("#f3f4f9"), radius: 6pt, inset: 4mm)[
    #grid(columns: (size + 4mm, 1fr), column-gutter: 4mm, align: horizon,
      box(width: size + 4mm, height: size + 4mm, fill: white, inset: 2mm, {
        for (y, row) in qr.enumerate() {
          for (x, bit) in row.clusters().enumerate() {
            if bit == "1" { place(dx: x * cell, dy: y * cell, rect(width: cell + 0.05mm, height: cell + 0.05mm, fill: ink, stroke: none)) }
          }
        }
      }),
      [#text(weight: "semibold")[#tr("Pass zum Scannen", "Pass to scan")] \ #text(size: 9pt, fill: secondary)[#tr("Der QR-Code enthält diese Seite als kurzen Text, ohne Link und ohne Daten im Internet. Eine Kamera-App zeigt ihn an.", "The QR code holds this page as short text, with no link and no data on the internet. A camera app shows it.")]],
    )
  ]
  #v(3mm)
]
#text(size: 8.5pt, fill: secondary)[
  #tr("Diese Notizen stammen aus einem Verbraucher-Rohdatenexport und sind nicht im Labor bestätigt. Andere, nicht getestete Varianten können das Ergebnis ändern. Roots Local ist kein Medizinprodukt. Ändere keine Medikamente und keine Dosis aufgrund dieser Seite. Wenn dich ein Ergebnis beschäftigt, sprich mit einer Ärztin oder einem Arzt; nur eine Laboruntersuchung kann es bestätigen.", "These notes come from a consumer raw data export and are not lab-confirmed. Untested variants can change the result. Roots Local is not a medical device. Do not change any medicine or dose because of this page. If a result concerns you, talk to a physician; only a laboratory test can confirm it.") \
  #tr("Referenzkatalog", "Reference catalog") #report.catalog_version · Roots Local #report.version
]
