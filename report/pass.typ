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
#block(width: 100%, fill: rgb("#e2efff"), radius: 6mm, inset: (x: 8mm, y: if dense { 4.5mm } else { 7mm }))[#text(size: if dense { 22pt } else { 28pt }, weight: "extrabold", tracking: -0.02em, fill: rgb("#0d4fa3"))[#tr("Medikamentenpass", "Medicine pass")]]
#v(1mm)
#text(fill: secondary)[#tr("Studienwissen zu Genvarianten, die beeinflussen können, wie Medikamente wirken.", "What studies report about gene variants that can affect how medicines work.")]
#v(if dense { 3mm } else { 6mm })

#if medicines.len() == 0 [
  #tr("Für diese Datei liegen keine pharmakogenetischen Schlussfolgerungen vor.", "There are no drug-response conclusions for this file.")
] else [
  #block(fill: rgb("#fbefdc"), inset: if dense { 2.5mm } else { 3.5mm }, radius: 6pt, width: 100%)[
    #set text(size: if dense { 8.5pt } else { 9.5pt })
    #strong(tr("Nur zur Information.", "For information only.")) #tr("Diese Seite ist kein medizinischer Befund und keine Empfehlung zu Medikamenten oder Dosen. Sie fasst zusammen, was Studien über einzelne Genvarianten berichten, die in deiner Rohdatei vorkommen.", "This page is not a medical result and not a recommendation about medicines or doses. It summarizes what studies report about individual gene variants found in your raw data file.")
  ]
  #v(if dense { 4mm } else { 6mm })
  #let levels = (
    strong: (tr("Vorher ärztlich klären", "Ask your doctor first"), rgb("#b3261e"), rgb("#fbe9e7")),
    check: (tr("Dosis prüfen lassen", "Have the dose checked"), rgb("#9a5b00"), rgb("#fbefdc")),
    unclear: (tr("Nicht eindeutig", "Not clear"), rgb("#5b6675"), rgb("#eef1f4")),
    usual: (tr("Übliche Dosis", "Usual dose"), rgb("#1a7f43"), rgb("#e3f3e9")),
  )
  #let chip(level, small: false) = {
    let (label, fg, bg) = levels.at(level)
    box(fill: bg, inset: (x: if small { 1.6mm } else { 2.2mm }, y: if small { 0.8mm } else { 1.2mm }), radius: 3pt, text(size: if small { 7.5pt } else { 8.5pt }, weight: "semibold", fill: fg, label))
  }
  #let by-id = (:)
  #for f in medicines { by-id.insert(f.id, f) }
  #let entries = report.at("medicines", default: ()).filter(e => e.id in by-id)
  #text(size: 12pt, weight: "bold")[#tr("Wirkstoffe nach Gen", "Medicines by gene")]
  #v(1mm)
  #set text(size: if dense { 8.5pt } else { 9.5pt })
  #table(columns: (46%, 1fr, auto), stroke: (x, y) => if y > 0 { (top: 0.5pt + rgb("#e3e5ee")) }, inset: (x: 0pt, y: if dense { 2.4pt } else { 4pt }), column-gutter: 4mm,
    table.header(
      text(size: 8pt, fill: secondary)[#tr("Gen und Ergebnis", "Gene and result")],
      text(size: 8pt, fill: secondary)[#tr("Wirkstoffe", "Medicines")],
      text(size: 8pt, fill: secondary)[#tr("Was das heißt", "What it means")],
    ),
    ..entries.map(e => {
      let f = by-id.at(e.id)
      let plain = if f.at("headline", default: none) != none { f.headline } else { f.conclusion }
      (
        [#text(weight: "bold", e.gene) #text(size: if dense { 8pt } else { 8.5pt }, plain)#if f.confidence != none [ #text(size: 7pt, fill: secondary, "· " + confidence(f.confidence))]#if plain != f.conclusion [ \ #text(size: if dense { 6.5pt } else { 7.5pt }, fill: secondary, f.conclusion)]],
        e.drugs.map(d => if lang == "de" { d.at(0) } else { d.at(1) }).join(", "),
        chip(e.level, small: dense),
      )
    }).flatten())
  #let rest = medicines.filter(f => not entries.any(e => e.id == f.id or f.id in e.at("covers", default: ())))
  #if rest.len() > 0 [
    #v(2mm)
    #text(size: 8.5pt)[*#tr("Weitere Ergebnisse:", "Other results:")* #rest.map(f => [#gene(f): #(if f.at("headline", default: none) != none { f.headline } else { f.conclusion })]).join("; ")]
  ]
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
      [#text(weight: "semibold")[#tr("Pass zum Scannen", "Pass to scan")] \ #text(size: 9pt, fill: secondary)[#tr("Mit der Handykamera scannen: Die Liste öffnet sich auf rootslocal.maximilianauer.at. Sie steckt im Code selbst und wird nicht ins Internet gesendet.", "Scan with a phone camera: the list opens on rootslocal.maximilianauer.at. It is stored in the code itself and is not sent to the internet.")]],
    )
  ]
  #v(3mm)
]
#text(size: 8.5pt, fill: secondary)[
  #tr("Dieser Pass stammt aus einem Verbraucher-Rohdatenexport und ist nicht im Labor bestätigt. Andere, nicht getestete Varianten können das Ergebnis ändern. Roots Local ist kein Medizinprodukt. Ändere keine Medikamente und keine Dosis aufgrund dieser Seite. Wenn dich ein Ergebnis beschäftigt, sprich mit einer Ärztin oder einem Arzt; nur eine Laboruntersuchung kann es bestätigen.", "This pass comes from a consumer raw data export and is not lab-confirmed. Untested variants can change the result. Roots Local is not a medical device. Do not change any medicine or dose because of this page. If a result concerns you, talk to a physician; only a laboratory test can confirm it.") \
  #tr("Referenzkatalog", "Reference catalog") #report.catalog_version · Roots Local #report.version
]
