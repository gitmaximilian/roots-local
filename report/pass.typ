// One page of medicine notes for information: what studies report about the drug-response variants in the file.
#let report = json("report.json")
#let lang = report.options.language
#let tr(de, en) = if lang == "de" { de } else { en }
#let theme = rgb("#1f3a8a")
#let ink = rgb("#17181c")
#let secondary = rgb("#555b6b")
#set document(title: "Roots Local · " + tr("Medikamenten-Notizen", "Medicine notes"))
#set text(font: "Figtree", lang: lang, size: 10pt, fill: ink)
#set page(paper: "a4", margin: (x: 20mm, top: 20mm, bottom: 16mm))
#let confidence(value) = (high: tr("Gut belegt", "Well proven"), moderate: tr("Wahrscheinlich", "Likely"), low: tr("Nur ein Hinweis", "Just a hint")).at(value)
#let first-sentence(text) = text.split(". ").at(0).trim(".") + "."
#let medicines = report.findings.filter(f => f.section.starts-with("15.") and f.conclusion != none)
#let dense = medicines.len() > 6
#let gene(f) = if f.at("gene", default: none) != none { f.gene } else { f.checks.at(0).gene }

#text(size: 10pt, weight: "bold")[Roots Local]
#v(2mm)
#block(width: 100%, fill: rgb("#e2efff"), radius: 6mm, inset: (x: 8mm, y: 7mm))[#text(size: 28pt, weight: "extrabold", tracking: -0.02em, fill: rgb("#0d4fa3"))[#tr("Medikamenten-Notizen", "Medicine notes")]]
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
  #set text(size: if dense { 9pt } else { 10.5pt })
  #table(columns: (22%, 1fr, 13%), stroke: (x, y) => if y > 0 { (top: 0.5pt + rgb("#e3e5ee")) }, inset: (x: 0pt, y: if dense { 3pt } else { 5pt }), column-gutter: 4mm,
    table.header(
      text(size: 8.5pt, fill: secondary)[#tr("Gen", "Gene")],
      text(size: 8.5pt, fill: secondary)[#tr("Ergebnis und Fachbefund", "Result and technical finding")],
      text(size: 8.5pt, fill: secondary)[#tr("Sicherheit", "Confidence")],
    ),
    ..medicines.map(f => (
      [#text(weight: "semibold", gene(f)) \ #text(size: 8pt, fill: secondary, f.checks.map(c => c.id).join(", "))],
      [#text(weight: "medium", if f.at("headline", default: none) != none { f.headline } else { f.conclusion }) \ #text(size: 8.5pt, fill: secondary, f.conclusion)],
      text(size: 9pt, confidence(f.confidence)),
    )).flatten())
]
#v(1fr)
#text(size: 8.5pt, fill: secondary)[
  #tr("Diese Notizen stammen aus einem Verbraucher-Rohdatenexport und sind nicht im Labor bestätigt. Andere, nicht getestete Varianten können das Ergebnis ändern. Roots Local ist kein Medizinprodukt. Ändere keine Medikamente und keine Dosis aufgrund dieser Seite. Wenn dich ein Ergebnis beschäftigt, sprich mit einer Ärztin oder einem Arzt; nur eine Laboruntersuchung kann es bestätigen.", "These notes come from a consumer raw data export and are not lab-confirmed. Untested variants can change the result. Roots Local is not a medical device. Do not change any medicine or dose because of this page. If a result concerns you, talk to a physician; only a laboratory test can confirm it.") \
  #tr("Referenzkatalog", "Reference catalog") #report.catalog_version · Roots Local #report.version
]
