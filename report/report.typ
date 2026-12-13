#let report = json("report.json")
#let lang = report.options.language
#let tr(de, en) = if lang == "de" { de } else { en }
#let theme = rgb("#1f3a8a")
#let sun = rgb("#ffd166")
#let ink = rgb("#17181c")
#let secondary = rgb("#555b6b")
#let paper = rgb("#e6eaf8")
#let panel = rgb("#f3f4f9")
#let hairline = rgb("#e3e5ee")
#let status-color = (personal: rgb("#1a7f43"), research: rgb("#9a5b00"), missing: rgb("#5b6675"))
#set document(title: "Roots Local · " + tr("DNA-Report", "DNA report"))
#set text(font: "Figtree", lang: lang, size: 10pt, fill: ink)
#set par(leading: 0.72em, spacing: 1.1em, justify: false)
#set heading(numbering: none)
#show heading: set text(fill: ink)
#show heading.where(level: 1): it => {
  set text(size: 24pt, weight: "extrabold", tracking: -0.02em)
  block(above: 12mm, below: 7mm, sticky: true, [#metadata("head") <layout-mark> #it.body])
}
#show heading.where(level: 3): it => block(above: 6mm, below: 2.5mm, sticky: true, text(size: 10.5pt, weight: "bold", it.body))
#show heading.where(level: 2): it => {
  set text(size: 14pt, weight: "bold")
  block(above: 8mm, below: 3mm, sticky: true, [#metadata("head") <layout-mark> #it.body])
}
#show link: set text(fill: theme)
#show raw: set text(font: "DejaVu Sans Mono", size: 0.9em)
#set page(
  paper: "a4", margin: (x: 18mm, top: 18mm, bottom: 18mm),
  header: context if counter(page).get().first() > 1 {
    set text(size: 8pt, fill: secondary)
    let here-page = here().page()
    // The chapter that opens on this page, else the one still running.
    let all = query(heading.where(level: 1))
    let opening = all.filter(h => h.location().page() == here-page)
    let before = all.filter(h => h.location().page() < here-page)
    let name = if opening.len() > 0 { opening.first().body } else if before.len() > 0 { before.last().body } else { tr("DNA-Report", "DNA report") }
    grid(columns: (1fr, auto), column-gutter: 8mm, align: (left, right), [Roots Local], name)
  },
  footer: context if counter(page).get().first() > 1 {
    set text(size: 8pt, fill: secondary)
    grid(columns: (1fr, auto), align: (left, right),
      [#tr("Referenzkatalog", "Reference catalog") #report.catalog_version],
      [#counter(page).display() / #counter(page).final().first()])
  }
)
#let status(value) = (personal: tr("Ergebnis", "Result"), research: tr("Nur Studienhinweis", "Study hint only"), missing: tr("Ohne Ergebnis", "No result")).at(value)
#let confidence(value) = (high: tr("Gut belegt", "Well proven"), moderate: tr("Wahrscheinlich", "Likely"), low: tr("Nur ein Hinweis", "Just a hint")).at(value)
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
      text(size: 7.5pt, weight: "medium", fill: secondary, g))
  }
}
// 1300 → "1.300" in German, "1,300" in English.
#let thousands(n) = {
  let digits = str(n)
  let out = ""
  for (i, c) in digits.clusters().enumerate() {
    // German as in the app (de-AT): a narrow no-break space between groups.
    if i > 0 and calc.rem(digits.len() - i, 3) == 0 { out += tr("\u{202f}", ",") }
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
  (if score.at("ancestry", default: false) {
    tr("Von 100 Menschen deiner Herkunft haben etwa " + n + " einen niedrigeren Score als du. ", "Of 100 people of your ancestry, about " + n + " have a lower score than you. ")
  } else {
    tr("Von 100 Menschen der Studie haben etwa " + n + " einen niedrigeren Score als du. ", "Of 100 people in the study, about " + n + " have a lower score than you. ")
  }) + if middle {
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
    block(breakable: false, width: 100%, fill: paper, radius: 6pt, inset: (x: 11pt, y: 10pt), above: 9pt, below: 9pt,
      grid(columns: (30mm, 1fr), column-gutter: 4mm, row-gutter: 8pt,
        ..rows.map(r => (text(size: 8.5pt, weight: "semibold", fill: theme, r.at(0)), text(size: 9.5pt, r.at(1)))).flatten()))
  }
}
#let details(..pairs) = grid(columns: (22mm, 1fr), column-gutter: 3mm, row-gutter: 5pt,
  ..pairs.pos().map(r => (text(size: 7.5pt, fill: secondary, r.at(0)), text(size: 8pt, r.at(1)))).flatten())
#let world-rows = (
  "...................nn..n..n.nnnnnn...xxxxxxxxxxxxxxxe.............................x...........xxx.......................",
  "...................nn...n.nnnnn.nn.......xxxxxxxxxxxe.........................x........xxxxxxxxxxxxx.x.....x............",
  "......nnnn............nnnn..n.nnnnnxx.....xxxxxxxxx.................ee............xx.xxxxxxxxxxxxxxxxxxxxxxxxxxxx.......",
  "n....nnnnnnnnnnnnnnnnnnnnnnnnnnnn.n.xxx...xxxxxxx................eeeeeeeex..xxxxxxxx.xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
  "......nnnnnnnnnnnnnnnnnnnnnnnnnnn.nxxx.....xxx.......ee.........eee.eeeeexxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx.",
  ".....nnnnnnnnnnnnnnnnnnnnnnnn.....nx........xx................eeee.eeeeeexxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx.x.xxx..",
  "........n.....nnnnnnnnnnnnnnn.....nnn.n...................e...e.ee..eeeeexxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx......x......",
  "................nnnnnnnnnnnnnnn...nnnnnn..................e.....e..eeeeeexxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx.......xx......",
  ".................nnnnnnnnnnnnnnnn.nnnnnnn................e.eeeeeeeeeeeeeexxxxxxxxxxxxxxxxxxooooooooooooooooo....x.......",
  "...................nnnnnnnnnnnnnnnnnnn.....................eeeeeeeeeeeeeexxxxxxxxxxxxxxxxxxooooooooooooooooo............",
  "...................nnnnnnnnnnnnnnnnnnn.....................eeeeeeeeeee.e.xxxxxxxxxxxxxxxxxxooooooooooooooo.o............",
  "...................nnnnnnnnnnnnnnnnnn....................e.eee.eeeeee....xxxxxxxxxxxxxxxxxxoooooooooooooo..o............",
  "...................nnnnnnnnnnnnnnnn......................eee.....eee..mmmmmmmmmmmxxxxxxxxxxooooooooo.oo.................",
  "...................nnnnnnnnnnnnnnnn......................eee....e..e.mmmmmmmmmmmmxxxxxxxxxxoooooooooo.o...o.............",
  "....................nnnnnnnnnnnnnn........................mmmmm.........mmmmmmmmsssssssssssooooooooo....oo..............",
  ".....................nnnnnnnnnnnn........................mmmmmmmm..mm...mmmmmmmmsssssssssssoooooooooo..o................",
  ".......................nnnnn....n.......................mmmmmmmmmmmmmmm.mmmm.mmmsssssssssssoooooooooo...................",
  "........................nnnn...........................mmmmmmmmmmmmmmmmmmmmmm...sssssssssssooooooooo....................",
  ".........................nn......n.....................mmmmmmmmmmmmmmmmm.mmmmmmm...sssssss.ooooooo......................",
  ".........................nnn..n.....n..................aaaaaaaaaaaaaaaam..mmmmm.....ssss...oooo.o.......................",
  "...........................nnnn.......................aaaaaaaaaaaaaaaaamm.mmmm......sss....ooooo....o...................",
  "..............................nn......................aaaaaaaaaaaaaaaaammmmm.........ss......ooo........................",
  "...............................n...nnn.n...............aaaaaaaaaaaaaaaaaaaaaa........ss........o........................",
  "..................................nnnnnn................aaaaaaaaaaaaaaaaaaaaa........................o..................",
  "..................................nnnnnnnnn..............a....aaaaaaaaaaaaaa................o.....oo....................",
  "..................................nnnnnnnnn....................aaaaaaaaaaaa..................oo.ooo.....................",
  ".................................nnnnnnnnnnnn..................aaaaaaaaaaa....................o..oo.o...o...............",
  ".................................nnnnnnnnnnnnnn.................aaaaaaaaa.....................o..........ooo............",
  ".................................nnnnnnnnnnnnnnn................aaaaaaaaa.......................oo........ooo...........",
  "..................................nnnnnnnnnnnnnn................aaaaaaaaa...............................................",
  "...................................nnnnnnnnnnnn.................aaaaaaaaaa..a..........................xx..x............",
  "....................................nnnnnnnnnnn.................aaaaaaaaa..aa........................xxxxx.xx...........",
  ".....................................nnnnnnnnnn.................aaaaaaaa...a........................xxxxxxxxx...........",
  ".....................................nnnnnnnnn...................aaaaaaa..aa......................xxxxxxxxxxxx..........",
  "....................................nnnnnnnn.....................aaaaaa...........................xxxxxxxxxxxxx.........",
  "....................................nnnnnnnn.....................aaaaaa...........................xxxxxxxxxxxxx.........",
  "....................................nnnnnnn.......................aaaa.............................xxxxxxxxxxxx.........",
  "....................................nnnnnn........................a................................x......xxxx..........",
  "...................................nnnnnn..................................................................xxx........x.",
  "...................................nnnn...............................................................................x.",
  "....................................nn...............................................................................x..",
  "...................................nnn..............................................................................x...",
  "...................................nn...................................................................................",
  "...................................nn...................................................................................",
)

// ---------- Shared pieces of the insights pages ----------
#let region-color = (
  AFR: rgb("#b5651d"), EUR: rgb("#2456c9"), EAS: rgb("#0b7a63"), SAS: rgb("#b0284a"),
  MID: rgb("#7446b8"), AMR: rgb("#a8841a"), WEA: rgb("#4a5fae"),
  NWE: rgb("#2456c9"), FIN: rgb("#5b7fe0"), SEU: rgb("#1f3a8a"),
  NGA: rgb("#b5651d"), WAF: rgb("#d9a066"), EAF: rgb("#7a4312"),
  CHN: rgb("#0b7a63"), JPN: rgb("#5fb39f"), SEA: rgb("#07513f"),
  NWS: rgb("#b0284a"), BGD: rgb("#d77a8e"), SIN: rgb("#761a31"),
)
#let region-name(id) = (
  AFR: tr("Afrika", "Africa"), EUR: tr("Europa", "Europe"), EAS: tr("Ostasien", "East Asia"), SAS: tr("Südasien", "South Asia"),
  MID: tr("Naher Osten und Nordafrika", "Middle East and North Africa"), AMR: tr("Amerika (indigen)", "Americas (Indigenous)"), WEA: tr("Europa, Naher Osten und Südasien", "Europe, Middle East and South Asia"),
  NWE: tr("Nord- und Westeuropa", "North and West Europe"), FIN: tr("Finnland", "Finland"), SEU: tr("Südeuropa", "Southern Europe"),
  WAF: tr("Westafrika (Gambia, Sierra Leone)", "West Africa (Gambia, Sierra Leone)"), NGA: tr("Nigeria", "Nigeria"), EAF: tr("Ostafrika (Kenia)", "East Africa (Kenya)"),
  CHN: tr("China", "China"), JPN: tr("Japan", "Japan"), SEA: tr("Südostasien (Vietnam, Südchina)", "South-East Asia (Vietnam, southern China)"),
  NWS: tr("Pakistan und Nordwestindien", "Pakistan and north-west India"), BGD: tr("Bangladesch", "Bangladesh"), SIN: tr("Südindien und Sri Lanka", "South India and Sri Lanka"),
).at(id, default: id)
#let within-name(id) = (AFR: tr("Innerhalb Afrikas", "Within Africa"), EUR: tr("Innerhalb Europas", "Within Europe"), EAS: tr("Innerhalb Ostasiens", "Within East Asia"), SAS: tr("Innerhalb Südasiens", "Within South Asia")).at(id, default: id)

// Ancestry along the chromosomes: two stripes per autosome, one per copy.
#let painting-block(painting) = {
  let longest = calc.max(..painting.lengths.map(l => l.at(1)))
  let width = 150mm
  let pct(v) = str(int(calc.round(v * 100))) + " %"
  [
    #for (id, share) in painting.shares [
      #box(width: 3mm, height: 3mm, radius: 0.6mm, fill: region-color.at(id, default: secondary)) #h(1mm) #text(size: 8.5pt)[#region-name(id) *#pct(share)*] #h(4mm)
    ]
    #v(2mm)
    #for (name, length) in painting.lengths {
      let w = width * length / longest
      let segments = painting.segments.filter(s => s.chromosome == name)
      grid(columns: (7mm, auto), align: horizon, column-gutter: 1mm,
        align(right, text(size: 7pt, fill: secondary, name)),
        box(width: w, height: 3.4mm, radius: 0.8mm, clip: true, fill: rgb("#d9dde6"), {
          for s in segments {
            let x = w * s.start / length
            let sw = w * (s.end - s.start) / length
            let alpha = if s.certainty < 0.6 { 55% } else { 0% }
            place(dx: x, dy: 0mm, rect(width: sw, height: 1.6mm, fill: region-color.at(s.first, default: secondary).transparentize(alpha)))
            place(dx: x, dy: 1.8mm, rect(width: sw, height: 1.6mm, fill: region-color.at(s.second, default: secondary).transparentize(alpha)))
          }
        }))
      v(0.8mm, weak: true)
    }
  ]
}
// Maternal and paternal line: name, the way down the tree and how well the file fits.
#let lineage-block(lineages) = {
  let pct(v) = str(calc.round(v * 100)) + " %"
  let one(title, l, empty) = [
    #text(size: 8.5pt, weight: "bold", fill: secondary, title) \
    #if l != none [
      #text(size: 15pt, weight: "extrabold", l.haplogroup) \
      #text(size: 8pt, fill: secondary, (l.path + (l.haplogroup,)).join(" › "))
    ] else [#text(size: 9pt, empty)]
  ]
  let mt = lineages.maternal
  let y = lineages.paternal
  grid(columns: (1fr, 1fr), column-gutter: 8mm,
    [
      #one(tr("Mutterlinie", "Maternal line"), mt, if lineages.mt_calls > 0 { tr("Zu wenige Stellen der Mitochondrien-DNA.", "Too few positions of mitochondrial DNA.") } else { tr("Keine Mitochondrien-DNA in der Datei.", "No mitochondrial DNA in the file.") })
      #if mt != none [ \ #text(size: 8pt)[#tr("Übereinstimmung mit dem Stammbaum ", "Match with the tree ")#pct(mt.quality)#tr(", aus ", ", from ")#thousands(mt.tested)#tr(" gelesenen Stellen.", " positions read.")#if mt.quality < 0.8 [ #tr("Unsicher: Die Datei passt zu keinem Zweig gut.", "Uncertain: the file fits no branch well.")]]]
    ],
    [
      #one(tr("Vaterlinie", "Paternal line"), y, if lineages.pattern == "xx" { tr("Frauen haben kein Y-Chromosom. Die Vaterlinie lässt sich über einen männlichen Verwandten bestimmen.", "Women have no Y chromosome. The paternal line can be found through a male relative.") } else if lineages.y_calls > 0 { tr("Zu wenige Stellen des Y-Chromosoms.", "Too few positions of the Y chromosome.") } else { tr("Kein Y-Chromosom in der Datei.", "No Y chromosome in the file.") })
      #if y != none [ \ #text(size: 8pt)[#str(y.found) #tr("von", "of") #str(y.expected) #tr("geprüften Stellen auf dem Weg dorthin passen.", "checked positions on the way there fit.")]]
    ])
}
// "In simulations the estimate was off by n points on average", or nothing.
#let typical-error(error) = if error == none { "" } else {
  let n = str(calc.max(1, int(calc.round(error * 100))))
  tr(" In Simulationen lag die Schätzung im Mittel um " + n + " Prozentpunkte daneben.", " In simulations the estimate was off by " + n + " percentage points on average.")
}
#let pct(v) = str(int(calc.round(v * 100))) + " %"
// Land as dots on a 3° grid; each reference region is filled as strongly as its share.
#let world-map(regions, width) = {
  let codes = (a: "AFR", e: "EUR", o: "EAS", s: "SAS", m: "MID", n: "AMR")
  let share = (:)
  for r in regions { share.insert(r.id, r.share) }
  let cols = world-rows.first().len()
  let step = width / cols
  box(width: width, height: step * world-rows.len(), {
    for (y, row) in world-rows.enumerate() {
      for (x, cell) in row.clusters().enumerate() {
        if cell != "." {
          let id = codes.at(cell, default: none)
          let fill = if id == none { rgb("#d9dde6") } else {
            let v = share.at(id, default: 0)
            region-color.at(id).transparentize(if v < 0.01 { 84% } else { 70% - 70% * calc.sqrt(v) })
          }
          place(dx: x * step + step * 0.15, dy: y * step + step * 0.15, circle(radius: step * 0.35, fill: fill))
        }
      }
    }
  })
}
// Bars with the calibrated range as a line with end marks.
#let share-bars(regions, width: 62mm, name: 30mm) = grid(columns: (name, width, 1fr), row-gutter: 3mm, column-gutter: 3mm, align: horizon,
  ..regions.sorted(key: r => -r.share).map(r => (
    text(size: 9.5pt, region-name(r.id)),
    box(width: width, height: 3.4mm, {
      place(rect(width: 100%, height: 100%, radius: 1.7mm, fill: rgb("#eef1f4")))
      place(rect(width: calc.max(r.share * width, 0.8mm), height: 100%, radius: 1.7mm, fill: region-color.at(r.id)))
      place(dx: r.low * width, dy: 1.7mm - 0.3pt, line(length: calc.max((r.high - r.low) * width, 0.4mm), stroke: 0.6pt + ink))
      place(dx: r.low * width, dy: 0.6mm, line(length: 2.2mm, angle: 90deg, stroke: 0.6pt + ink))
      place(dx: r.high * width, dy: 0.6mm, line(length: 2.2mm, angle: 90deg, stroke: 0.6pt + ink))
    }),
    [#text(size: 9.5pt, weight: "bold", pct(r.share)) #if pct(r.low) != pct(r.high) [#text(size: 7.5pt, fill: secondary)[#pct(r.low)–#pct(r.high)]]],
  )).flatten())
// The four steps of evidence, this result's step marked.
#let evidence-steps = (
  (tr("Eine Studie", "One study"), tr("Ein Zusammenhang aus einzelnen Studien oder dem Labor.", "A link from single studies or the lab.")),
  (tr("Mehrere Studien", "Several studies"), tr("Mehrere große Studien fanden denselben Zusammenhang.", "Several large studies found the same link.")),
  (tr("Klinisch belegt", "Clinically proven"), tr("Die Variante ist in der Medizin gut untersucht.", "The variant is well studied in medicine.")),
  (tr("Leitlinie", "Guideline"), tr("Eine ärztliche Leitlinie (CPIC oder DPWG) nennt diese Variante.", "A medical guideline (CPIC or DPWG) names this variant.")),
)
#let evidence-ladder(tier) = box(grid(columns: 4, column-gutter: 1mm,
  ..evidence-steps.enumerate().map(((i, step)) => box(
    fill: if i == tier { theme } else if i < tier { theme.lighten(75%) } else { panel },
    radius: 2pt, inset: (x: 1.6mm, y: 1mm),
    text(size: 7.5pt, weight: if i == tier { "bold" } else { "regular" }, fill: if i == tier { white } else { secondary }, step.at(0))))))
#let med-levels = (
  strong: (tr("Vorher ärztlich klären", "Ask your doctor first"), rgb("#b3261e"), rgb("#fbe9e7")),
  check: (tr("Dosis prüfen lassen", "Have the dose checked"), rgb("#9a5b00"), rgb("#fbefdc")),
  unclear: (tr("Nicht eindeutig", "Not clear"), rgb("#5b6675"), rgb("#eef1f4")),
  usual: (tr("Übliche Dosis", "Usual dose"), rgb("#1a7f43"), rgb("#e3f3e9")),
)
#let med-chip(level) = {
  let (label, fg, bg) = med-levels.at(level)
  box(fill: bg, inset: (x: 2mm, y: 1.1mm), radius: 3pt, text(size: 8pt, weight: "semibold", fill: fg, label))
}

// One result as one unit on the page: it never breaks, unless it is taller
// than the page body; then it breaks once, between the reader part and the
// technical part. The marks let the layout check find split units.
#let unit(color, body) = layout(size => {
  let whole = block(breakable: false, width: 100%, inset: (left: 12pt, y: 2pt), stroke: (left: 2pt + color), body)
  let tall = measure(whole, width: size.width).height > 235mm
  block(width: 100%, above: 7mm, below: 7mm, breakable: tall, {
    [#metadata(if tall { "start-split" } else { "start" }) <layout-mark>]
    if tall { block(breakable: true, width: 100%, inset: (left: 12pt, y: 2pt), stroke: (left: 2pt + color), body) } else { whole }
    [#metadata("end") <layout-mark>]
  })
})
#let card(finding) = {
  let color = status-color.at(finding.status)
  let reader = [
    #let tier = report.at("evidence", default: (:)).at(finding.id, default: none)
    #grid(columns: (1fr, auto), align: (left + horizon, right + horizon),
      [#pill(finding.status)#if finding.confidence != none [ #h(4pt) #caption(confidence(finding.confidence))]],
      if tier != none { evidence-ladder(tier) })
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
  ]
  unit(color, [
    #reader
    #v(2pt)
    #context {
      let target = query(label("detail-" + finding.id))
      if target.len() > 0 {
        let page = str(counter(page).at(target.first().location()).first())
        link(label("detail-" + finding.id), text(size: 8pt, fill: secondary)[#tr("Fachliche Details, Marker und Quellen: Seite", "Technical details, markers and sources: page") #page])
      }
    }
  ])
}
// The technical part of a result, in the appendix "Technical details".
#let technical(finding) = {
    let rows = ()
    if finding.conclusion != none and field(finding, "headline") != none {
      rows.push((tr("Fachlicher Befund", "Technical finding"), finding.conclusion))
    }
    {
      rows += (
        (tr("Evidenz", "Evidence"), {
          let tier = report.at("evidence", default: (:)).at(finding.id, default: none)
          if tier != none [#box(fill: theme, radius: 2pt, inset: (x: 1.4mm, y: 0.6mm), text(size: 7pt, weight: "bold", fill: white, evidence-steps.at(tier).at(0))) #h(1mm) #text(size: 7.5pt, fill: secondary, evidence-steps.at(tier).at(1)) \ ]
          finding.evidence
          let m = report.at("measured", default: (:)).at(finding.id, default: none)
          if m != none [ \ #text(size: 8.5pt, fill: secondary)[#tr("Gemessen", "Measured"): #m.at(0) #tr("von", "of") #m.at(1) #tr("nötigen Stellen", "needed positions")]]
        }),
        (tr("Studienpopulation", "Study population"), finding.population),
        (tr("Grenzen", "Limits"), finding.limits),
      )
    }
    if "score" in finding and finding.score.percentile != none {
      rows.push((tr("Abdeckung", "Coverage"), [#finding.score.matched / #finding.score.total #tr("Genorte des Scores in der Datei", "of the score's loci in the file"), GWAS Catalog #finding.score.release]))
    }
    if "study" in finding {
      rows.push((tr("Merkmal in der Studie", "Reported trait"), finding.study.reported_trait))
      rows.push((tr("Signifikanz", "Significance"), [p = #finding.study.p_value]))
      if finding.study.effect != "" {
        rows.push((tr("Berichteter Effekt", "Reported effect"), [#finding.study.effect #finding.study.effect_context]))
      }
    }
    if finding.checks.len() > 0 {
      rows.push((tr("Marker", "Markers"), finding.checks.map(check => [#raw(check.id) #check.gene#if check.coordinate != none [, #check.coordinate]: #check.status#if check.call != none [ #h(2pt) #raw(check.call)]]).join(linebreak())))
    }
    rows.push((tr("Quellen", "Sources"), finding.sources.map(source => link(source.at(1), source.at(0))).join(linebreak())))
    block(width: 100%, breakable: false, above: 5mm, below: 0pt)[
      #metadata("start") <layout-mark>
      #link(label("finding-" + finding.id), text(size: 9.5pt, weight: "bold", fill: ink, finding.title))
      #h(4pt) #link(label("finding-" + finding.id), text(size: 7.5pt, fill: secondary, context {
        let target = query(label("finding-" + finding.id))
        if target.len() > 0 [#tr("Seite", "page") #counter(page).at(target.first().location()).first()]
      }))
      #v(3pt, weak: true)
      #text(size: 8pt, fill: secondary)[#finding.summary #finding.message]
      #v(4pt, weak: true)
      #details(..rows)
      #metadata("end") <layout-mark>
    ]
}

// A score in a few lines: the text every score shares stands once on the reading page.
#let score-bands = ((0, 10), (10, 30), (30, 70), (70, 90), (90, 100))
#let score-band-labels = (
  tr("untere 10 %", "bottom 10%"),
  tr("10–30 %", "10–30%"),
  tr("mittlerer Bereich, 30–70 %", "middle range, 30–70%"),
  tr("70–90 %", "70–90%"),
  tr("obere 10 %", "top 10%"),
)
#let score-band(p) = score-bands.position(b => p < b.at(1) or b.at(1) == 100)
#let band-bar(p, width) = {
  let range = score-bands.at(score-band(p))
  box(width: width, height: 6pt, radius: 3pt, fill: panel, stroke: 0.5pt + hairline,
    place(dx: range.at(0) * width / 100, rect(width: (range.at(1) - range.at(0)) * width / 100, height: 6pt, radius: 3pt, fill: theme)))
}
#let score-card(f) = {
  let p = f.score.percentile
  let plain = field(f, "plain")
  block(breakable: false, width: 100%, above: 5mm, below: 5mm, inset: (left: 11pt, y: 2pt), stroke: (left: 2pt + theme))[
    #metadata("start") <layout-mark>
    #grid(columns: (1fr, 46mm), column-gutter: 6mm, align: (left + top, left + top),
      [#text(size: 11pt, weight: "semibold", f.title) \ #text(size: 10pt, weight: "semibold", fill: theme)[#headline(f)]],
      [#v(2pt) #band-bar(p, 46mm) \ #caption(score-band-labels.at(score-band(p)))],
    )
    #v(4pt, weak: true)
    #set par(spacing: 0.5em)
    #text(size: 9.5pt, percentile-text(f.score))
    #if plain != none [
      #text(size: 9pt)[#plain.about]
      #if field(plain, "action") != none [#text(size: 9pt)[*#tr("Was du tun kannst", "What you can do"):* #plain.action]]
    ]
    #text(size: 7.5pt, fill: secondary)[#f.score.matched / #f.score.total #tr("Genorte in der Datei", "loci in the file") · #f.population · GWAS Catalog #f.score.release · #f.sources.map(source => link(source.at(1), source.at(0))).join(", ")#if f.checks.len() > 0 [ \ #tr("Stärkste Marker", "Strongest markers"): #f.checks.map(c => [#c.id #c.gene#if report.options.include_calls and c.call != none [ #c.call]: #lower(c.status)]).join("; ")]]
    #metadata("end") <layout-mark>
  ]
}

#let mark(size) = box(width: size, height: size, {
  place(rect(width: size, height: size, radius: size * 0.23, fill: theme))
  place(dx: size * 0.26, dy: size * 0.26, circle(radius: size * 0.24, stroke: size * 0.08 + white))
  place(dx: size * 0.48, dy: size * 0.48, circle(radius: size * 0.08, fill: white))
})

// ---------- Overview pages, the same look as the app ----------
#let area-tint = (food: rgb("#fff1e3"), heart: rgb("#ffe5ea"), mind: rgb("#e6e8ff"), body: rgb("#dcf5ee"), medicines: rgb("#e2efff"), looks: rgb("#f4e9ff"), origins: rgb("#f6ecd6"), health: rgb("#eef1f4"))
#let area-ink = (food: rgb("#9a4600"), heart: rgb("#a3122f"), mind: rgb("#2f3aa6"), body: rgb("#0b6352"), medicines: rgb("#0d4fa3"), looks: rgb("#6b2fa0"), origins: rgb("#6f5200"), health: rgb("#3d4a5c"))
#let area-order = ("food", "heart", "mind", "body", "medicines", "looks", "origins", "health")
#let area-name(id) = (
  food: tr("Essen & Trinken", "Food & drink"),
  heart: tr("Herz & Kreislauf", "Heart & circulation"),
  mind: tr("Schlaf & Kopf", "Sleep & mind"),
  body: tr("Bewegung & Körper", "Exercise & body"),
  medicines: tr("Medikamente", "Medicines"),
  looks: tr("Aussehen & Sinne", "Looks & senses"),
  origins: tr("Herkunft", "Origins"),
  health: tr("Gesundheit", "Health"),
).at(id)
#let when-order = ("now", "checkup", "yearly", "situation", "habit")
#let when-name(id) = (
  now: tr("Jetzt", "Now"),
  checkup: tr("Beim nächsten Arzttermin", "At your next doctor's visit"),
  yearly: tr("Regelmäßig", "Regularly"),
  situation: tr("Wenn es dich betrifft", "If it applies to you"),
  habit: tr("Im Alltag", "Every day"),
).at(id)
#let by-id = {
  let map = (:)
  for f in report.findings { map.insert(f.id, f) }
  map
}
#let ov = report.overview
#let ranked = ov.findings.filter(e => e.id in by-id)
#let steps = ov.steps
// A score's headline names only the direction, so its topic leads, as in the app.
#let short-headline(f) = if field(f, "headline") != none {
  if field(f, "score") != none { f.title + ": " + f.headline } else { f.headline }
} else if f.conclusion != none { f.conclusion } else { f.title }
// Three round dots for how well the research backs a result.
#let sure-dots(value) = {
  let n = (high: 3, moderate: 2, low: 1).at(value)
  box(baseline: -0.05em, stack(dir: ltr, spacing: 2pt, ..range(3).map(i => circle(radius: 2.6pt, fill: if i < n { theme } else { hairline }))))
  h(4pt)
  text(size: 8.5pt, fill: secondary, confidence(value))
}
// Where a person lies among 100 people: a line, the middle, a dot.
#let spread(p, width: 100%) = box(width: width, height: 9pt, {
  place(horizon, rect(width: 100%, height: 3pt, radius: 1.5pt, fill: hairline))
  place(dx: 50% - 0.5pt, rect(width: 1pt, height: 9pt, fill: secondary.lighten(30%)))
  place(dx: p * 1% - 4.5pt, circle(radius: 4.5pt, fill: theme, stroke: 1.5pt + white))
})
// A double helix with one bright spot: this is you.
#let helix(w, h) = {
  let n = 48
  let wave(sign) = curve(stroke: (paint: white.transparentize(if sign > 0 { 10% } else { 65% }), thickness: 3.2pt, cap: "round"),
    curve.move((0pt, h / 2 + sign * calc.sin(0rad) * h * 0.38)),
    ..range(1, n + 1).map(i => curve.line((w * i / n, h / 2 + sign * calc.sin(i / n * 2.6 * calc.pi * 1rad) * h * 0.38))))
  box(width: w, height: h, {
    for i in range(1, 9) {
      let x = w * i / 9
      let y = calc.sin(i / 9 * 2.6 * calc.pi * 1rad) * h * 0.38
      place(dx: x, dy: h / 2 - calc.abs(y), line(length: calc.abs(y) * 2, angle: 90deg, stroke: (paint: white.transparentize(70%), thickness: 2pt, cap: "round")))
    }
    place(wave(1))
    place(wave(-1))
    let x = w * 0.58
    place(dx: x - 6pt, dy: h / 2 + calc.sin(0.58 * 2.6 * calc.pi * 1rad) * h * 0.38 - 6pt, circle(radius: 6pt, fill: sun))
  })
}

// The person's own letters at the positions behind everyday results, as in
// the app: two per position, one from each parent, in the four base colours.
#let base-fill = (A: rgb("#2f9e5e"), C: rgb("#3d73e0"), G: rgb("#c98a12"), T: rgb("#6f7a8c"))
#let strip-picks = ranked.map(e => by-id.at(e.id)).filter(f => f.status == "personal" and f.conclusion != none and not is-clinical(f) and field(f, "score") == none).map(f => (f, f.checks.find(c => c.call != none and c.call.len() == 2 and c.call.clusters().all(b => b in base-fill)))).filter(p => p.at(1) != none)
#let genome-strip() = {
  let picks = strip-picks.slice(0, calc.min(10, strip-picks.len()))
  grid(columns: picks.len(), column-gutter: 2.2mm, row-gutter: 1.2mm,
    ..picks.map(p => {
      let (f, c) = p
      let tile(b) = box(width: 7.4mm, height: 7.4mm, radius: 1.8mm, fill: base-fill.at(b), align(center + horizon, text(size: 11.5pt, weight: "extrabold", fill: white, b)))
      link(label("finding-" + f.id), stack(spacing: 0.8mm, tile(c.call.at(0)), tile(c.call.at(1)), v(0.6mm), box(width: 7.4mm, align(center, text(size: 5.5pt, weight: "semibold", fill: rgb("#c9d3f5"), c.gene.split(regex("[\\s/]")).first())))))
    }))
}

#grid(columns: (auto, 1fr, auto), column-gutter: 3mm, align: horizon,
  mark(7mm),
  text(size: 11pt, weight: "bold")[Roots Local],
  if report.example { box(fill: sun, inset: (x: 8pt, y: 4pt), radius: 8pt, text(size: 8.5pt, weight: "bold")[#tr("Synthetisches Beispielprofil", "Synthetic example profile")]) })
#v(5mm)
#block(width: 100%, fill: theme, radius: 7mm, inset: (x: 10mm, y: if strip-picks.len() < 4 { 9mm } else { 7mm }), breakable: false)[
  #set text(fill: white)
  #grid(columns: if strip-picks.len() < 4 { (1fr, 52mm) } else { (1fr,) }, column-gutter: 6mm, align: horizon,
    [
      #if report.options.name != none [#text(size: 11pt, weight: "semibold", fill: sun, report.options.name) #v(2mm)]
      #text(size: 30pt, weight: "extrabold", tracking: -0.03em)[#par(leading: 0.42em, tr("Was deine DNA für deinen Alltag bedeutet", "What your DNA means for your everyday life"))]
      #v(4mm)
      #let areas-used = area-order.filter(a => ranked.any(e => e.area == a))
      #text(size: 12pt, fill: rgb("#c9d3f5"))[
        #text(fill: white, weight: "extrabold", str(ranked.len())) #tr("Ergebnisse in", "results in")
        #text(fill: white, weight: "extrabold", str(areas-used.len())) #if steps.len() > 0 [#tr("Lebensbereichen,", "areas of life,") #text(fill: white, weight: "extrabold", str(steps.len())) #tr("Vorschläge für dich.", "suggestions for you.")] else [#tr("Lebensbereichen.", "areas of life.")]
      ]
    ],
    ..if strip-picks.len() < 4 { (helix(52mm, 34mm),) } else { () })
  #if strip-picks.len() >= 4 [
    #v(4mm)
    #line(length: 100%, stroke: 0.5pt + white.transparentize(80%))
    #v(3mm)
    #genome-strip()
    #v(2mm)
    #text(size: 8.5pt, fill: rgb("#c9d3f5"), tr("Deine Buchstaben: je einer von Mutter und Vater", "Your letters: one from your mother, one from your father"))
  ]
]
#v(if strip-picks.len() < 4 { 7mm } else { 5mm })
#let act = ranked.filter(e => e.action != none)
#let know = ranked.filter(e => e.action == none and e.area in ("medicines", "health", "heart"))
#let curious = ranked.filter(e => e.action == none and e.area not in ("medicines", "health", "heart"))
#let priority-columns = (
  (tr("Handeln", "Act"), tr("Hier lohnt sich ein Schritt.", "A step is worth taking here."), act, sun),
  (tr("Gut zu wissen", "Good to know"), tr("Für Ärztin, Arzt oder Apotheke.", "For your doctor or pharmacy."), know, theme.lighten(55%)),
  (tr("Neugier", "Curiosity"), tr("Aussehen, Sinne, Herkunft und Alltag.", "Looks, senses, ancestry and everyday life."), curious, hairline),
).filter(c => c.at(2).len() > 0 or (c.at(0) == tr("Handeln", "Act") and not report.options.include_clinical))
#if ranked.len() > 0 [
  #text(size: 15pt, weight: "extrabold")[#tr("Was zu tun ist, was gut zu wissen ist", "What to do, what is good to know")]
  #v(3mm)
  #grid(columns: priority-columns.map(_ => 1fr), column-gutter: 3.5mm,
    ..priority-columns.map(((title, note, entries, accent)) => block(width: 100%, fill: panel, radius: 4mm, stroke: (top: 2.5pt + accent), inset: (x: 3.5mm, y: 3.5mm), breakable: false)[
      #text(size: 11.5pt, weight: "extrabold", title) \
      #text(size: 8pt, fill: secondary, note)
      #v(2.5mm)
      #if entries.len() == 0 [#text(size: 8.5pt, fill: secondary, tr("Medizinische Ergebnisse sind ausgeblendet.", "Medical results are hidden."))]
      #for entry in entries.slice(0, calc.min(3, entries.len())) {
        let f = by-id.at(entry.id)
        let step = steps.find(s => s.id == entry.action)
        block(below: 2.6mm, breakable: false, grid(columns: (3.2mm, 1fr), column-gutter: 2mm,
          box(inset: (top: 1.2mm), circle(radius: 1.4mm, fill: area-ink.at(entry.area))),
          [
            #link(label("finding-" + f.id), text(size: 9.5pt, weight: "bold", fill: ink, short-headline(f)))
            #if step != none [ \ #text(size: 8pt, weight: "semibold", fill: area-ink.at(entry.area), step.title)] else [ \ #text(size: 8pt, fill: secondary, area-name(entry.area))]
            #if f.confidence != none [ \ #v(0.6mm) #sure-dots(f.confidence)]
          ]))
      }
      #if entries.len() > 3 [#text(size: 8pt, fill: secondary)[#tr("und", "and") #(entries.len() - 3) #tr("weitere", "more")]]
    ]))
]
#v(1fr)
#block(width: 100%, fill: area-tint.health, radius: 4mm, inset: (x: 5mm, y: 4mm))[
  #text(size: 9pt)[*#tr("Keine Diagnose.", "Not a diagnosis.")* #tr("Roots Local ist kein Medizinprodukt und ersetzt keine ärztliche Beratung. Ergebnisse zu Gesundheit und Medikamenten bestätigt nur ein Labortest. Ändere oder setze Medikamente nie selbst ab.", "Roots Local is not a medical device and does not replace medical advice. Only a lab test confirms results about health and medicines. Never change or stop a medicine on your own.")#if not report.options.include_clinical [ #tr("Medizinische Ergebnisse sind in diesem Bericht ausgeblendet.", "Medical results are hidden in this report.")]]
]
#pagebreak()

// ---------- Your file and your ancestry ----------
#let chr-lengths = (("1", 249), ("2", 243), ("3", 198), ("4", 191), ("5", 181), ("6", 171), ("7", 159), ("8", 146), ("9", 141), ("10", 136), ("11", 135), ("12", 134), ("13", 115), ("14", 107), ("15", 103), ("16", 90), ("17", 81), ("18", 78), ("19", 59), ("20", 63), ("21", 48), ("22", 51), ("X", 155), ("Y", 59))
#let rule-findings = report.findings.filter(f => f.method not in ("score", "gwas", "genome") and "study" not in f)
#let off-chip = rule-findings.filter(f => f.status == "missing" and f.checks.len() > 0 and report.at("measured", default: (:)).at(f.id, default: (1, 1)).at(0) == 0)
#let file-check = {
  let s = report.summary
  let called = s.rows - s.no_call
  let rate = if s.rows > 0 { called / s.rows } else { 0 }
  let read = rule-findings.filter(f => f.status != "missing").len()
  let counts = (:)
  for (name, count) in s.chromosomes { counts.insert(name, count) }
  let density = chr-lengths.map(((name, mb)) => counts.at(name, default: 0) / mb)
  let densest = calc.max(1, ..density.slice(0, 22))
  let small = s.rows < 100000
  let verdict = if s.build == none { tr("Das Referenzgenom fehlt", "The reference genome is missing") } else if rate >= 0.99 and not small { tr("Sehr gut lesbar", "Very well readable") } else if rate >= 0.97 and not small { tr("Gut lesbar", "Well readable") } else if small { tr("Kleine Datei: nur ein Teil ist auswertbar", "Small file: only part can be analysed") } else { tr("Eingeschränkt lesbar", "Limited readability") }
  let sex = if s.sex_check.pattern == "xx" { "XX" } else if s.sex_check.pattern == "xy" { "XY" } else { "–" }
  let stat(label, value, note) = [#box(height: 2.2em, text(size: 8.5pt, fill: secondary, label)) \ #text(size: 17pt, weight: "extrabold", value) \ #text(size: 8pt, fill: secondary, note)]
  block(width: 100%, fill: panel, radius: 5mm, inset: 6mm, breakable: false)[
    #grid(columns: (1fr, 68mm), column-gutter: 7mm, align: horizon,
      [
        #text(size: 9pt, weight: "bold", fill: theme, tr("Deine Datei", "Your file")) \
        #text(size: 16pt, weight: "extrabold", verdict)
        #v(3mm)
        #grid(columns: (1fr, 1fr, 1fr), column-gutter: 4mm, align: top,
          stat(tr("Gelesene Stellen", "Positions read"), str(calc.round(rate * 1000) / 10).replace(".", if lang == "de" { "," } else { "." }) + " %", [#thousands(called) #tr("von", "of") #thousands(s.rows)]),
          stat(tr("Regeln mit Ergebnis", "Rules with a result"), str(read), [#tr("von", "of") #rule-findings.len()]),
          stat(tr("Chromosomen X und Y", "Chromosomes X and Y"), sex, if sex == "–" { tr("nicht bestimmbar", "undetermined") } else { tr("aus dem X-Muster", "from the X pattern") }))
        #v(2mm)
        #text(size: 8pt, fill: secondary)[#if s.build != none [#s.build] else [#tr("Referenzgenom unbekannt", "Reference genome unknown")]#if s.source != none [ · #s.source]#if s.conflicts > 0 [ · #thousands(s.conflicts) #tr("widersprüchliche Stellen", "conflicting positions")]]
      ],
      [
        #box(width: 100%, height: 26mm, grid(columns: chr-lengths.map(_ => 1fr), column-gutter: 0.8mm, align: bottom,
          ..chr-lengths.enumerate().map(((i, (name, mb))) => {
            let v = density.at(i) / densest
            let n = counts.at(name, default: 0)
            box(width: 100%, height: 22mm * mb / 249, radius: 1.2mm, fill: if n > 0 { theme.transparentize(75% - 75% * calc.min(1, v)) } else { hairline })
          })))
        #grid(columns: chr-lengths.map(_ => 1fr), column-gutter: 0.8mm,
          ..chr-lengths.enumerate().map(((i, (name, _))) => align(center, text(size: 5pt, fill: secondary, if calc.rem(i, 2) == 0 or i >= 22 { name } else { "" }))))
        #v(1mm)
        #text(size: 7.5pt, fill: secondary, tr("Je dunkler, desto mehr Stellen pro Chromosom.", "The darker, the more positions per chromosome."))
      ])
    #if off-chip.len() > 0 [
      #v(3mm)
      #text(size: 8.5pt)[*#off-chip.len() #tr("Regeln sind nicht auf deinem Chip:", "rules are not on your chip:")* #text(fill: secondary, off-chip.slice(0, calc.min(14, off-chip.len())).map(f => f.title).join(", "))#if off-chip.len() > 14 [ #tr("und", "and") #(off-chip.len() - 14) #tr("weitere", "more")].]
    ]
    #if report.at("sequence", default: none) != none [
      #v(2mm)
      #text(size: 8.5pt)[*#tr("Ganzgenom-Datei:", "Whole-genome file:")* #thousands(report.sequence.called) #tr("von", "of") #thousands(report.sequence.sites) #tr("Stellen sicher bestimmt, mittlere Lesetiefe", "positions called with confidence, median read depth") #report.sequence.median_depth×.]
    ]
  ]
}
#text(size: 18pt, weight: "extrabold")[#tr("Deine Datei und deine Herkunft", "Your file and your ancestry")]
#v(4mm)
#file-check
#if report.at("ancestry", default: none) != none [
  #v(5mm)
  #block(width: 100%, fill: area-tint.origins, radius: 5mm, inset: 6mm, breakable: false)[
    #let lead = report.ancestry.regions.sorted(key: r => -r.share).first()
    #text(size: 9pt, weight: "bold", fill: area-ink.origins, tr("Woher deine Vorfahren stammen", "Where your ancestors come from")) \
    #text(size: 16pt, weight: "extrabold")[#if lead.share >= 0.8 [#tr("Vor allem aus ", "Mostly from ")#region-name(lead.id).] else [#tr("Eine Mischung mehrerer Regionen.", "A mix of several regions.")]]
    #let detail = report.ancestry.at("detail", default: none)
    // With the split the card still has to fit on the page with the file check.
    #let (map, name, width) = if detail == none { (150mm, 30mm, 80mm) } else { (100mm, 52mm, 58mm) }
    #v(2mm)
    #align(center, world-map(report.ancestry.regions, map))
    #v(3mm)
    #share-bars(report.ancestry.regions, width: width, name: name)
    #if detail != none [
      #v(2.5mm)
      #text(size: 9.5pt, weight: "bold", within-name(detail.parent) + tr(", nur ein Hinweis", ", just a hint"))
      #v(1.5mm)
      #share-bars(detail.regions, width: width, name: name)
      #v(1mm)
      #text(size: 8pt, fill: secondary, tr("Die Teile einer Weltregion unterscheiden sich genetisch wenig.", "The parts of a world region differ little genetically.") + typical-error(detail.at("error", default: none)))
    ]
    #v(2mm)
    #text(size: 8pt, fill: secondary)[#tr("Geschätzt aus ", "Estimated from ")#thousands(report.ancestry.markers)#tr(" Stellen deiner Datei. Die Linie zeigt den Bereich, der in Simulationen den wahren Anteil in 9 von 10 Fällen enthält. Nur sechs große Weltregionen; Länder lassen sich so nicht unterscheiden.", " positions in your file. The line shows the range that held the true share in 9 of 10 simulated cases. Only six large world regions; countries cannot be told apart this way.")#typical-error(report.ancestry.at("error", default: none))]
  ]
]
#pagebreak()

#let areas-used = area-order.filter(a => ranked.any(e => e.area == a))
#if areas-used.len() > 0 [
  #block(below: 4mm, sticky: true, text(size: 18pt, weight: "extrabold")[#tr("Deine Lebensbereiche", "Your areas of life")])
  #grid(columns: (1fr, 1fr), gutter: 4mm,
    ..areas-used.map(a => {
      let entries = ranked.filter(e => e.area == a)
      let lead = by-id.at(entries.first().id)
      let step = steps.find(s => s.reasons.any(id => entries.any(e => e.id == id)))
      block(width: 100%, fill: area-tint.at(a), radius: 5mm, inset: 5mm, breakable: false)[
        #grid(columns: (1fr, auto), align: horizon,
          text(size: 10pt, weight: "extrabold", fill: area-ink.at(a), area-name(a)),
          box(fill: area-ink.at(a), radius: 6pt, inset: (x: 6pt, y: 2pt), text(size: 8.5pt, weight: "bold", fill: area-tint.at(a), str(entries.len()))))
        #v(2.5mm)
        #link(label("finding-" + lead.id), text(size: 13pt, weight: "extrabold", fill: ink, short-headline(lead)))
        #for e in entries.slice(1, calc.min(3, entries.len())) [
          #v(1.2mm)
          #link(label("finding-" + e.id), text(size: 9.5pt, fill: ink, short-headline(by-id.at(e.id))))
        ]
        #if step != none [
          #v(3mm)
          #block(width: 100%, fill: white, radius: 3mm, inset: (x: 3.5mm, y: 2.5mm))[
            #text(size: 8.5pt, weight: "bold", fill: area-ink.at(a), tr("Das kannst du tun", "What you can do")) \
            #text(size: 9.5pt, step.title)
          ]
        ]
      ]
    }))
]

#if steps.len() > 0 [
  #block(above: 8mm, below: 3mm, sticky: true, text(size: 18pt, weight: "extrabold")[#tr("Deine nächsten Schritte", "Your next steps")])
  #for w in when-order {
    let items = steps.filter(s => s.when == w)
    if items.len() > 0 {
      block(below: 2mm, sticky: true, text(size: 11pt, weight: "bold", when-name(w)))
      for s in items {
        block(width: 100%, fill: panel, radius: (right: 3mm), stroke: (left: 2.5pt + area-ink.at(s.area)), inset: (x: 4mm, y: 2.8mm), below: 2mm, breakable: false)[
          #text(size: 10.5pt, weight: "bold", s.title) \
          #text(size: 9.5pt, fill: secondary, s.short) \
          #if s.at("fits", default: ()).len() > 0 [#text(size: 8.5pt, weight: "bold")[#tr("Passt zu deinen Angaben:", "Fits what you told us:") #s.fits.join(" ")] \ ]
          #text(size: 8.5pt)[#tr("Weil:", "Because:") #s.reasons.slice(0, calc.min(3, s.reasons.len())).filter(id => id in by-id).map(id => link(label("finding-" + id), text(fill: theme, short-headline(by-id.at(id))))).join(", ")]
        ]
      }
      v(2mm)
    }
  }
]

#let compared = ranked.map(e => by-id.at(e.id)).filter(f => field(f, "score") != none and f.score.percentile != none).sorted(key: f => -calc.abs(f.score.percentile - 50)).slice(0, calc.min(8, ranked.filter(e => { let f = by-id.at(e.id); field(f, "score") != none and f.score.percentile != none }).len()))
#v(8mm)
#grid(columns: if compared.len() > 0 { (1.5fr, 1fr) } else { (1fr,) }, column-gutter: 7mm,
  ..(if compared.len() > 0 {
    ([
      #text(size: 14pt, weight: "extrabold")[#tr("Wo du im Vergleich liegst", "Where you stand compared to others")]
      #v(1.5mm)
      #text(size: 8.5pt, fill: secondary, tr("Der Punkt zeigt, wie viele von 100 Menschen einen niedrigeren Wert haben. Die Mitte ist 50.", "The dot shows how many of 100 people have a lower value. The middle is 50."))
      #v(3mm)
      #for f in compared {
        grid(columns: (1fr, 38mm, 8mm), column-gutter: 3mm, align: horizon, row-gutter: 0pt,
          link(label("finding-" + f.id), text(size: 9pt, fill: ink, f.title)),
          spread(f.score.percentile),
          align(right, text(size: 9.5pt, weight: "extrabold", str(int(calc.round(f.score.percentile))))))
        v(2.2mm)
      }
    ],)
  } else { () }),
  block(width: 100%, fill: paper, radius: 5mm, inset: 5mm, breakable: false)[
    #text(size: 14pt, weight: "extrabold")[#tr("Wie sicher ist das?", "How sure is this?")]
    #v(1.5mm)
    #text(size: 9pt, tr("Die Punkte zeigen, wie gut die Forschung ist. Nicht, wie wichtig das Thema ist.", "The dots show how good the research is. Not how important the topic is."))
    #v(3mm)
    #for level in ("high", "moderate", "low") {
      grid(columns: (1fr, auto), align: horizon,
        sure-dots(level),
        text(size: 11pt, weight: "extrabold", str(ranked.filter(e => by-id.at(e.id).confidence == level).len())))
      v(1.5mm)
    }
  ])
#if report.at("medicines", default: ()).len() > 0 or report.at("couple", default: none) != none { pagebreak() }
#if report.at("medicines", default: ()).len() > 0 [
  #block(below: 1.5mm, sticky: true, text(size: 18pt, weight: "extrabold")[#tr("Deine Medikamente", "Your medicines")])
  #text(size: 8.5pt, fill: secondary, tr("Nur zur Information: was Studien und Leitlinien zu deinen Genvarianten sagen. Ändere nie selbst eine Dosis. Den Medikamentenpass mit QR-Code gibt es als eigene Seite.", "For information only: what studies and guidelines say about your gene variants. Never change a dose on your own. The medicine pass with a QR code is available as a page of its own."))
  #v(3mm)
  #table(columns: (1fr, 20%, 36%), stroke: (x, y) => if y > 0 { (top: 0.5pt + hairline) }, inset: (x: 0pt, y: 5pt), column-gutter: 4mm,
    table.header(caption(tr("Wirkstoff", "Medicine")), caption(tr("Gen", "Gene")), caption(tr("Was das heißt", "What it means"))),
    ..report.medicines.map(e => (
      link(label("finding-" + e.id), text(size: 9.5pt, fill: ink, e.drugs.map(d => if lang == "de" { d.at(0) } else { d.at(1) }).join(", "))),
      text(size: 9pt, e.gene),
      med-chip(e.level),
    )).flatten())
]

#if report.at("couple", default: none) != none [
  #let couple-names = ("sickle-cell": tr("Sichelzellkrankheit", "Sickle cell disease"), "alpha-1": tr("Alpha-1-Antitrypsin-Mangel", "Alpha-1 antitrypsin deficiency"), haemochromatosis: tr("Erbliche Eisenüberladung", "Hereditary iron overload"), bche: tr("Lange Wirkung bestimmter Narkosemittel", "Long effect of some anaesthetics"))
  #let kinds = (severe: (tr("betroffen", "affected"), rgb("#b3261e"), rgb("#fbe9e7")), mild: (tr("leicht betroffen", "mildly affected"), rgb("#9a5b00"), rgb("#fbefdc")), situational: (tr("nur bei Narkose wichtig", "matters only for anaesthesia"), rgb("#9a5b00"), rgb("#fbefdc")), carrier: (tr("Anlageträger", "carrier"), theme, paper), "none": (tr("keine Variante", "no variant"), secondary, white))
  #let copy-name(c) = if c == "" { tr("üblich", "usual") } else if c == "BCHE atypisch" { tr("BCHE atypisch", "BCHE atypical") } else { c }
  #let results = report.couple.results
  #let shown = results.filter(r => r.first != none and r.second != none and (r.first.any(c => c != "") or r.second.any(c => c != "")))
  #let clear = results.filter(r => r.first != none and r.second != none and r not in shown)
  #let unread = results.filter(r => r.first == none or r.second == none)
  #let pct(v) = str(int(calc.round(v * 100))) + " %"
  #block(above: 8mm, below: 1.5mm, sticky: true, text(size: 18pt, weight: "extrabold")[#tr("Paar-Check", "Couple check")])
  #text(size: 8.5pt, fill: secondary, tr("Was ihr gemeinsam an ein Kind weitergeben könntet, für vier gut untersuchte Anlagen, die ein Chip direkt liest. Jedes Feld ist ein mögliches Kind mit gleicher Chance.", "What you could pass on together to a child, for four well-studied conditions a chip reads directly. Each cell is a possible child with the same chance."))
  #v(3mm)
  #grid(columns: (1fr, 1fr), gutter: 4mm,
    ..shown.map(r => {
      let carrier = r.outcomes.filter(o => o.kind == "carrier").map(o => o.chance).sum(default: 0)
      let kind-of(x, y) = {
        let pair = (x, y).sorted(key: c => (if c == "" { 1 } else { 0 }, c))
        let found = r.outcomes.find(o => o.copies == pair)
        if found == none { "none" } else { found.kind }
      }
      block(width: 100%, fill: panel, radius: 4mm, inset: 4mm, breakable: false)[
        #text(size: 11pt, weight: "extrabold", couple-names.at(r.id)) \
        #text(size: 9pt)[#if r.affected > 0 [#tr("Jedes Kind hätte eine Chance von ", "Each child would have a chance of ")*#pct(r.affected)*#tr(", betroffen zu sein.", " of being affected.")] else if carrier > 0 [#tr("Ein Kind kann die Anlage tragen (", "A child may carry the variant (")#pct(carrier)#tr("), wäre aber nicht betroffen.", "), but would not be affected.")] else [#tr("Keiner von euch trägt eine der geprüften Varianten.", "Neither of you carries one of the checked variants.")]]
        #v(2mm)
        #table(columns: (22mm, 1fr, 1fr), stroke: 0.5pt + hairline, inset: 4pt, align: center + horizon,
          text(size: 7pt, fill: secondary)[#tr("Partner", "Partner") → \ #tr("Du", "You") ↓],
          ..r.second.map(y => text(size: 8pt, weight: if y != "" { "bold" } else { "regular" }, copy-name(y))),
          ..r.first.map(x => (text(size: 8pt, weight: if x != "" { "bold" } else { "regular" }, copy-name(x)),
            ..r.second.map(y => {
              let (label, fg, bg) = kinds.at(kind-of(x, y))
              table.cell(fill: bg, text(size: 7.5pt, weight: "semibold", fill: fg, label))
            }))).flatten())
      ]
    }))
  #if clear.len() > 0 [#v(2mm) #text(size: 9pt)[#tr("Keine Variante bei euch beiden:", "No variant in either of you:") #clear.map(r => couple-names.at(r.id)).join(", ").]]
  #if unread.len() > 0 [#v(1mm) #text(size: 8.5pt, fill: secondary)[#tr("Nicht in beiden Dateien lesbar:", "Not readable in both files:") #unread.map(r => couple-names.at(r.id)).join(", ").]]
  #v(1mm)
  #text(size: 8pt, fill: secondary, tr("Ein Chip kann Varianten falsch lesen, und viele andere Anlagen sind nicht geprüft. Vor einer Entscheidung hilft eine genetische Beratung mit Labortest.", "A chip can misread variants, and many other conditions are not checked. Before a decision, genetic counselling with a lab test helps."))
]

#pagebreak(weak: true)


#if not report.options.short [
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
    (tr("Perzentil", "Percentile"), tr("Ein Perzentil von 80 heißt: Von 100 Menschen der Vergleichsgruppe haben etwa 80 einen niedrigeren Score als du. Verglichen wird mit Menschen deiner Herkunft, wenn die Herkunft geschätzt werden konnte, sonst mit der Studie. 50 ist genau die Mitte.", "A percentile of 80 means: of 100 people in the comparison group, about 80 have a lower score than you. The comparison is with people of your ancestry when it could be estimated, otherwise with the study. 50 is exactly the middle.")),
    (tr("Relatives Risiko", "Relative risk"), tr("Um wie viel ein Risiko steigt, verglichen mit Menschen ohne die Variante. 2-fach heißt doppelt so häufig, sagt aber nicht, wie häufig.", "How much a risk rises compared with people without the variant. Twofold means twice as common, but not how common.")),
    (tr("Absolutes Risiko", "Absolute risk"), tr("Wie viele von 100 Menschen es tatsächlich trifft. Erst diese Zahl zeigt, ob ein Risiko groß oder klein ist.", "How many in 100 people are actually affected. Only this number shows whether a risk is large or small.")),
    (tr("Sicherheit", "Confidence"), tr("Wie gut die Regel hinter einem Befund belegt ist, nicht wie wahrscheinlich etwas bei dir eintritt.", "How well the rule behind a finding is supported, not how likely something is to happen to you.")),
  ).map(r => (text(weight: "semibold", r.at(0)), r.at(1))).flatten()
)
#v(5mm)
#let any-score = report.findings.find(f => field(f, "method") == "score")
#if any-score != none [
  #v(4mm)
  #heading(level: 2, tr("Was für alle genetischen Scores gilt", "What applies to every genetic score"))
  #set par(spacing: 0.6em)
  #any-score.summary #any-score.message
  #if field(any-score, "plain") != none [#any-score.plain.background]
  #text(fill: secondary)[#any-score.limits]
  #caption([#tr("Evidenz", "Evidence"): #any-score.evidence. #tr("Jeder Score zeigt einen groben Bereich statt eines genauen Werts.", "Every score shows a coarse range instead of an exact value.")])
]
#v(5mm)
#block(fill: paper, radius: 6pt, inset: 11pt, width: 100%)[
  #tr("Gene sind selten das Schicksal. Bei den meisten Merkmalen zählen Lebensstil, Umwelt und Zufall mehr als einzelne Varianten. Ein Beispiel: Erhöht eine Variante ein Risiko von 2 auf 4 von 100 Menschen, ist das relativ eine Verdoppelung, absolut aber nur 2 von 100 mehr.", "Genes are rarely destiny. For most traits, lifestyle, environment and chance matter more than single variants. An example: if a variant raises a risk from 2 to 4 in 100 people, that doubles it in relative terms, but in absolute terms it is only 2 more in 100.")
]
#pagebreak(weak: true)

#pagebreak(weak: true)
]

#if not report.options.short [
  #outline(title: [#tr("Inhalt", "Contents")], depth: 1, indent: auto)
  #pagebreak(weak: true)
]

// Every result the report shows, one line each, linked to its full card.
#let page-of(id) = context {
  let found = query(label("finding-" + id))
  if found.len() > 0 {
    link(label("finding-" + id), text(size: 8.5pt, fill: secondary, str(counter(page).at(found.first().location()).first())))
  }
}
#let dots(value) = {
  let n = (high: 3, moderate: 2, low: 1).at(value)
  box(baseline: -0.05em, stack(dir: ltr, spacing: 1.8pt, ..range(3).map(i => circle(radius: 2.2pt, fill: if i < n { theme } else { hairline }))))
}
#heading(level: 1, [#tr("Alle Ergebnisse auf einen Blick", "All results at a glance")])
#text(size: 9pt, fill: secondary, tr("Jedes Ergebnis in einer Zeile. Ein Klick auf den Titel oder die Seitenzahl führt zur ausführlichen Erklärung.", "Every result in one line. Click the title or the page number to go to the full explanation."))
// The legend: what each colour and mark means.
#let glance-areas = area-order.filter(a => ranked.any(e => e.area == a))
#block(width: 100%, above: 4mm, below: 2mm, fill: panel, radius: 3mm, inset: (x: 4mm, y: 3mm), breakable: false, {
  set text(size: 8.5pt)
  grid(columns: (auto, 1fr), column-gutter: 4mm, row-gutter: 2.4mm, align: (left + horizon, left + horizon),
    text(weight: "bold", tr("Farbe", "Colour")),
    glance-areas.map(a => box[#box(baseline: -0.05em, circle(radius: 1.3mm, fill: area-ink.at(a))) #h(1mm) #area-name(a)]).join(h(3.5mm)),
    text(weight: "bold", tr("Gelb", "Yellow")),
    [#box(baseline: 0.15em, rect(width: 6mm, height: 3mm, radius: 1mm, fill: sun.lighten(55%))) #h(1mm) #tr("Hier lohnt sich ein Schritt; was du tun kannst, steht in der Zeile.", "A step is worth taking here; the row says what you can do.")],
    text(weight: "bold", tr("Punkte", "Dots")),
    [#sure-dots("high") #h(3mm) #sure-dots("moderate") #h(3mm) #sure-dots("low") #h(3mm) #text(fill: secondary, tr("Wie gut die Forschung ist, nicht wie wichtig das Thema ist.", "How good the research is, not how important the topic is."))],
  )
})
#{
  let shown = report.findings.filter(f => f.status != "missing" and not hidden-medical(f))
  for chapter in report.chapters {
    let own = shown.filter(f => f.section.split(".").first() == chapter.id)
    let extra = chapter.id == "01" and report.at("ancestry", default: none) != none
    if own.len() == 0 and not extra { continue }
    let plain = own.filter(f => field(f, "method") != "score" or field(f, "score") == none or f.score.percentile == none)
    let scores = own.filter(f => f not in plain)
    block(above: 5mm, below: 2.5mm, sticky: true, context {
      let target = query(label("chapter-" + chapter.id))
      if target.len() > 0 {
        grid(columns: (1fr, 7mm), column-gutter: 3mm, align: (left + bottom, right + bottom),
          link(label("chapter-" + chapter.id), text(size: 11.5pt, weight: "extrabold", fill: ink, chapter.title)),
          align(right, link(label("chapter-" + chapter.id), text(size: 8.5pt, fill: secondary, str(counter(page).at(target.first().location()).first())))))
      } else { text(size: 11.5pt, weight: "extrabold", chapter.title) }
    })
    if extra {
      text(size: 8.5pt, fill: secondary, tr("Herkunft nach Weltregionen, Mutter- und Vaterlinie und die Herkunft entlang der Chromosomen stehen am Anfang des Kapitels.", "Ancestry by world region, maternal and paternal line and ancestry along the chromosomes are at the start of the chapter."))
      v(2mm)
    }
    for f in plain {
      let entry = ranked.find(e => e.id == f.id)
      let area = if entry != none { entry.area } else { none }
      let step = if entry != none and entry.action != none { steps.find(s => s.id == entry.action) } else { none }
      let med = report.at("medicines", default: ()).find(m => m.id == f.id)
      let tone = if area != none { area-ink.at(area) } else { secondary }
      block(width: 100%, breakable: false, above: 0pt, below: 1.2mm, radius: 2mm, inset: (x: 2mm, y: 1.7mm),
        fill: if step != none { sun.lighten(55%) } else { none },
        grid(columns: (2.6mm, 1fr, auto, 7mm), column-gutter: 2.5mm, align: (left + top, left + top, right + top, right + top),
          box(inset: (top: 1mm), circle(radius: 1.3mm, fill: tone)),
          link(label("finding-" + f.id))[
            #text(size: 9pt, weight: "semibold", fill: ink, f.title) \
            #text(size: 8.5pt, weight: "medium", fill: tone.darken(10%), short-headline(f))
            #if step != none [ \ #text(size: 8.5pt, fill: ink)[*#tr("Was du tun kannst:", "What you can do:")* #step.title]]
          ],
          [#if med != none [#med-chip(med.level) #h(2mm)]#dots(f.confidence)],
          page-of(f.id),
        ))
    }
    if scores.len() > 0 {
      v(2mm)
      text(size: 8.5pt, fill: secondary, tr("Genetische Scores: Der Punkt zeigt, wie viele von 100 Menschen einen niedrigeren Wert haben; der Strich ist die Mitte.", "Genetic scores: the dot shows how many of 100 people have a lower value; the line is the middle."))
      v(1.5mm)
      grid(columns: (1fr, 16mm, 6mm, 5mm, 1fr, 16mm, 6mm, 5mm), column-gutter: (2mm, 2mm, 1.5mm, 6mm, 2mm, 2mm, 1.5mm), row-gutter: 2.2mm, align: horizon,
        ..scores.map(f => (
          link(label("finding-" + f.id), text(size: 8.5pt, fill: ink, f.title)),
          spread(f.score.percentile),
          align(right, text(size: 8.5pt, weight: "bold", str(int(calc.round(f.score.percentile))))),
          align(right, page-of(f.id)),
        )).flatten())
    }
  }
  let missing = report.findings.filter(f => f.status == "missing" and not hidden-medical(f)).len()
  let hidden = report.findings.filter(f => hidden-medical(f)).len()
  if missing > 0 or hidden > 0 {
    v(4mm)
    text(size: 8.5pt, fill: secondary)[
      #if missing > 0 [#missing #tr("Themen ohne Ergebnis in deiner Datei stehen am Ende jedes Kapitels.", "topics without a result in your file are listed at the end of each chapter.")]
      #if hidden > 0 [#hidden #tr("medizinische Themen sind ausgeblendet.", "medical topics are hidden.")]
    ]
  }
}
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
  #let seq = report.sequence
  #heading(level: 2, [#tr("Ganzgenom-Datei", "Whole-genome file")])
  #thousands(seq.sites) #tr("Stellen in deinem Erbgut geprüft, jede im Mittel", "places in your genome checked, each read on average") #seq.median_depth#tr("-mal.", " times.")
  #thousands(seq.called) #tr("davon sicher genug bestimmt, um sie zu nutzen.", "of them were clear enough to use.")
  #parbreak()
  #if seq.merge.applied [
    #seq.merge.filled #tr("Lücken in deiner Rohdatei gefüllt", "gaps in your raw data filled"),
    #seq.merge.confirmed #tr("Werte aus der Rohdatei bestätigt", "values from your raw data confirmed"),
    #seq.merge.conflicts #tr("Widersprüche. Dort zählt die Rohdatei.", "disagreements. Your raw data wins there.")
  ] else [
    #tr("Die Datei passt nicht zum Referenzgenom deiner Rohdaten. Sie wurde gelesen, aber nicht eingerechnet.", "The file uses a different reference genome than your raw data. It was read but not included.")
  ]
  #parbreak()
  #caption([#tr("Referenz", "Reference") #seq.build, #thousands(seq.reads) #tr("Lesestücke ausgewertet.", "reads used.")])
  #if report.options.include_calls and seq.targets.len() > 0 [
    #v(2mm)
    #table(columns: (1fr, 1.4fr, auto, auto), stroke: (x, y) => if y > 0 { (top: 0.5pt + hairline) }, inset: (x: 0pt, y: 4pt), column-gutter: 4mm,
      caption([Marker]), caption([Position]), caption(tr("Lesetiefe", "Read depth")), caption(tr("Ergebnis", "Result")),
      ..seq.targets.map(target => (raw(target.id), text(size: 8.5pt, target.coordinate), text(size: 8.5pt, str(target.depth)), if target.call != none { raw(target.call) } else { text(size: 8.5pt, fill: secondary, "–") })).flatten())
  ]
]

#for chapter in report.chapters {
  let chapter-findings = report.findings.filter(f => f.section.split(".").first() == chapter.id)
  let has-import = (chapter.id == "01" and (report.external.origins.len() > 0 or report.maternal_lineage != none or report.at("painting", default: none) != none or (report.at("lineages", default: none) != none and (report.lineages.maternal != none or report.lineages.paternal != none)))) or (chapter.id == "02" and report.external.matches.len() + report.external.segments.len() > 0)
  if not report.options.short or has-import or (chapter.id == "14" and (report.scores.len() > 0 or report.clinical != none)) or chapter-findings.any(f => f.status != "missing") {
    let shows = has-import or chapter-findings.any(f => f.status != "missing" and not hidden-medical(f)) or chapter.id in ("03", "14") and (report.scores.len() > 0 or report.clinical != none or chapter.id == "03")
    if not report.options.short and shows { pagebreak(weak: true) } else { v(6mm, weak: true) }
    [#heading(level: 1, [#text(fill: secondary, weight: "regular")[#chapter.id ·] #chapter.title]) #label("chapter-" + chapter.id)]
    if chapter.id == "01" and report.at("ancestry", default: none) != none {
      let pct(v) = str(calc.round(v * 100)) + " %"
      let bars(regions, width: 90mm, name: 34mm) = {
        grid(columns: (name, width, 1fr), row-gutter: 2.6mm, column-gutter: 4mm, align: horizon,
          ..regions.sorted(key: r => -r.share).map(r => (
            text(size: 9.5pt, region-name(r.id)),
            box(width: width, height: 3.2mm, {
              place(rect(width: 100%, height: 100%, radius: 1.6mm, fill: rgb("#eef1f4")))
              place(rect(width: calc.max(r.share * width, 0.6mm), height: 100%, radius: 1.6mm, fill: region-color.at(r.id, default: ink)))
              place(dx: r.low * width, dy: 1.6mm - 0.3pt, line(length: calc.max((r.high - r.low) * width, 0.4mm), stroke: 0.6pt + ink))
            }),
            [#text(size: 9.5pt, weight: "bold", pct(r.share)) #if pct(r.low) != pct(r.high) [#text(size: 8pt, fill: secondary)[#pct(r.low)–#pct(r.high)]]],
          )).flatten())
      }
      heading(level: 2, tr("Deine Herkunft in Zahlen", "Your ancestry in numbers"))
      let detail = report.ancestry.at("detail", default: none)
      let (name, width) = if detail == none { (34mm, 90mm) } else { (52mm, 72mm) }
      bars(report.ancestry.regions, width: width, name: name)
      if detail != none {
        v(2mm)
        text(size: 9.5pt, weight: "semibold", within-name(detail.parent) + tr(", nur ein Hinweis", ", just a hint"))
        v(1mm)
        bars(detail.regions, width: width, name: name)
        v(1mm)
        text(size: 8.5pt, fill: secondary, tr("Die Teile einer Weltregion unterscheiden sich genetisch wenig.", "The parts of a world region differ little genetically.") + typical-error(detail.at("error", default: none)))
      }
      v(1mm)
      text(size: 8.5pt, fill: secondary, tr("Die Linie zeigt den Bereich, der den wahren Anteil in Simulationen in 9 von 10 Fällen enthält. Geschätzt aus ", "The line shows the range that holds the true share in 9 of 10 simulated cases. Estimated from ") + thousands(report.ancestry.markers) + tr(" Stellen deiner Datei.", " positions in your file.") + typical-error(report.ancestry.at("error", default: none)))
    }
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
    let empty-sections = ()
    let hidden-here = ()
    let missing-here = ()
    for section in chapter.sections {
      let all-own = chapter-findings.filter(f => f.section == section.id)
      hidden-here += all-own.filter(f => f.status != "missing" and hidden-medical(f))
      missing-here += all-own.filter(f => f.status == "missing" and not hidden-medical(f))
      hidden-here += all-own.filter(f => f.status == "missing" and hidden-medical(f))
      // Shown in full: results with an answer. Missing and hidden ones are listed once per chapter.
      let own = all-own.filter(f => f.status != "missing" and not hidden-medical(f))
      let cross = report.findings.filter(f => section.id in f.cross and (not report.options.short or f.status != "missing"))
      let has-clinvar = section.id == "14.1" and report.clinical != none
      let has-scores = section.id == "14.4" and report.scores.len() > 0
      let has-maternal = section.id == "01.3" and report.maternal_lineage != none
      let lineages = report.at("lineages", default: none)
      let has-lineages = section.id == "01.3" and lineages != none and (lineages.maternal != none or lineages.paternal != none)
      let painting = report.at("painting", default: none)
      let has-painting = section.id == "01.2" and painting != none
      let special = section.id in ("03.1", "03.4")
      if own.len() == 0 and not has-clinvar and not has-scores and not has-maternal and not has-lineages and not has-painting and not special {
        empty-sections.push(section)
      } else {
        heading(level: 2, [#text(fill: secondary, weight: "regular")[#section.id ·] #section.title])
        if not report.options.short { block(sticky: true, below: 1.1em, caption(section.scope)) }
        if has-painting {
          block(width: 100%, fill: area-tint.origins, radius: 4mm, inset: 5mm, breakable: false, painting-block(painting))
          text(size: 8.5pt, fill: secondary, tr("Für jeden Abschnitt schätzt ein Modell, aus welcher Weltregion die beiden Kopien des Chromosoms stammen. Welche Kopie von welchem Elternteil kommt, lässt sich ohne die Eltern nicht sagen; oben und unten sind deshalb beliebig. Europa, Naher Osten und Südasien sind sich zu ähnlich, um sie hier zu trennen, und teilen eine Farbe. Aus ", "For each stretch a model estimates which world region the two copies of the chromosome come from. Which copy comes from which parent cannot be told without the parents, so top and bottom are arbitrary. Europe, the Middle East and South Asia are too similar to tell apart here and share one colour. From ") + thousands(painting.markers) + tr(" Stellen deiner Datei. In Simulationen gemischter Herkunft stimmte die Zuordnung an mindestens ", " positions in your file. In simulations of mixed ancestry the assignment was right at ") + str(int(calc.round(painting.accuracy * 100))) + tr(" % der Stellen. Blasse Abschnitte sind unsicher.", " % of the positions or more. Pale stretches are uncertain."))
          parbreak()
        }
        if has-lineages {
          block(width: 100%, fill: area-tint.origins, radius: 4mm, inset: 5mm, breakable: false, lineage-block(lineages))
          text(size: 8.5pt, fill: secondary, tr("Die Mitochondrien-DNA erbst du nur von deiner Mutter, das Y-Chromosom nur ein Sohn von seinem Vater. Eine Haplogruppe ist der Zweig dieser einen Linie im Stammbaum der Menschheit. Sie beschreibt nur eine von vielen Tausend Ahnenlinien und sagt nichts über Aussehen, Gesundheit oder Volkszugehörigkeit.", "You inherit mitochondrial DNA only from your mother, and a son inherits the Y chromosome only from his father. A haplogroup is the branch of this one line in the family tree of humankind. It describes just one of many thousands of ancestral lines and says nothing about looks, health or ethnicity.") + " " + (lineages.maternal, lineages.paternal).filter(l => l != none).map(l => l.release).join(" · ") + ".")
          parbreak()
        }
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
        if own.len() == 0 and section.id == "03.1" {
          [#report.summary.rows #tr("Zeilen aus", "rows from") #report.summary.format · #tr("Referenzgenom", "Reference genome") #(if report.summary.build == none { tr("unbekannt", "unknown") } else { report.summary.build }).]
        } else if own.len() == 0 and section.id == "03.4" {
          link(label("method"), [#tr("Siehe Methodik und Abdeckung.", "See methods and coverage.")])
        }
        for finding in own {
          if field(finding, "method") == "score" and field(finding, "score") != none and finding.score.percentile != none {
            [#score-card(finding) #label("finding-" + finding.id)]
          } else {
            [#card(finding) #label("finding-" + finding.id)]
          }
        }
        let shown-cross = cross.filter(f => f.status != "missing" and not hidden-medical(f))
        if shown-cross.len() > 0 {
          caption([#tr("Siehe auch", "See also"): #shown-cross.map(f => link(label("finding-" + f.id), f.title)).join(", ")])
        }
      }
    }
    if missing-here.len() > 0 {
      heading(level: 3, outlined: false, tr("Ohne Ergebnis in deiner Datei", "No result in your file"))
      block(sticky: true, below: 0.8em, caption(tr("Deine Datei enthält die nötigen Stellen nicht vollständig.", "Your file does not fully contain the positions needed.")))
      for f in missing-here {
        let m = report.at("measured", default: (:)).at(f.id, default: none)
        [#text(size: 9pt)[#box(f.title)#label("finding-" + f.id)]#if m != none [ #caption([· #m.at(0) #tr("von", "of") #m.at(1) #tr("Stellen", "positions")])] \ ]
      }
    }
    if hidden-here.len() > 0 {
      heading(level: 3, outlined: false, tr("Medizinische Themen, ausgeblendet", "Medical topics, hidden"))
      block(sticky: true, below: 0.8em, caption(tr("Du kannst sie beim Export einschließen.", "You can include them when exporting.")))
      text(size: 9pt, hidden-here.map(f => [#box(f.title)#label("finding-" + f.id)]).join(", "))
    }
    if empty-sections.len() > 0 and not report.options.short {
      v(3mm)
      caption([#tr("Für diese Abschnitte enthält der Katalog noch keine Regel", "The catalog has no rule yet for these sections"): #empty-sections.map(x => box[#x.id · #x.title]).join(", ").])
    }
  }
}

// ---------- Technical details of every result card, in the order of the cards ----------
#let carded = report.chapters.map(chapter => (chapter, chapter.sections.map(section => report.findings.filter(f => f.section == section.id and f.status != "missing" and not hidden-medical(f) and not (field(f, "method") == "score" and field(f, "score") != none and f.score.percentile != none))).flatten()))
#if carded.any(c => c.at(1).len() > 0) [
  #pagebreak(weak: true)
  #heading(level: 1, [#tr("Fachliche Details", "Technical details")]) <details>
  #text(size: 9pt, fill: secondary, tr("Für Fachleute und zum Nachprüfen: zu jedem Ergebnis der fachliche Befund, die Evidenz, die Studienpopulation, die Grenzen, die gelesenen Marker und die Quellen. Ein Klick auf den Titel führt zurück zur Erklärung.", "For experts and for checking: for every result the technical finding, the evidence, the study population, the limits, the markers read and the sources. Click a title to go back to its explanation."))
  #columns(2, gutter: 7mm, {
    for (chapter, list) in carded {
      if list.len() == 0 { continue }
      block(above: 7mm, below: 0pt, sticky: true, text(size: 10.5pt, weight: "extrabold")[#text(fill: secondary, weight: "regular")[#chapter.id ·] #chapter.title])
      for f in list [#technical(f) #label("detail-" + f.id)]
    }
  })
]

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
  columns(3, gutter: 5mm, {
    set text(size: 7.5pt)
    set par(spacing: 0.35em, leading: 0.35em)
    for entry in report.variant_index {
      link(label("finding-" + entry.at(2)), [#entry.at(0) · #entry.at(1)])
      linebreak()
    }
  })
}
