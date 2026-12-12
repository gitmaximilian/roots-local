"""Plain-language texts for the rules added in catalog 1.9.0.

Same layout as traits_health.py. Positions, alleles and frequencies were
checked against Ensembl (GRCh38 and GRCh37) and gnomAD genomes on
December 11, 2026; see docs/catalogs.md.
"""

TRAITS = {
    "hfe-h63d": dict(
        title=("Eisenspeicher: HFE H63D", "Iron storage: HFE H63D"),
        gene="HFE",
        about=(
            "H63D ist die zweite häufige Variante im Eisengen HFE, neben C282Y. Sie macht das Eiweiß nur wenig schwächer. Allein führt sie fast nie zu zu viel Eisen im Körper.",
            "H63D is the second common variant in the iron gene HFE, next to C282Y. It weakens the protein only a little. On its own it almost never leads to too much iron in the body.",
        ),
        background=(
            "Etwa jeder vierte Mensch in Europa trägt H63D. Zusammen mit einer Kopie C282Y (siehe HFE C282Y) kann eine leichte Eisenüberladung entstehen, meist ohne Beschwerden.",
            "About one in four people in Europe carries H63D. Together with one copy of C282Y (see HFE C282Y), a mild iron overload can develop, usually without symptoms.",
        ),
        action=(
            "Meist ist nichts zu tun. Bei zwei Kopien oder zusammen mit C282Y: Wenn ohnehin Blut abgenommen wird, lass auch Ferritin und Transferrinsättigung messen. Nimm Eisenpräparate nur nach ärztlichem Rat.",
            "Usually nothing to do. With two copies, or together with C282Y: when blood is taken anyway, also have ferritin and transferrin saturation measured. Take iron supplements only on medical advice.",
        ),
        sources=[("GeneReviews: HFE Hemochromatosis", "https://www.ncbi.nlm.nih.gov/books/NBK1440/")],
        results=[
            ("Übliche Form von HFE an der Stelle H63D", "Usual form of HFE at the H63D position",
             "Du hast die Variante H63D nicht.",
             "You do not carry the H63D variant."),
            ("Eine Kopie H63D, meist ohne Folgen", "One copy of H63D, usually without effect",
             "Du hast eine Kopie. Allein hat das fast nie Folgen. Nur zusammen mit einer Kopie C282Y kann sich etwas mehr Eisen ansammeln.",
             "You carry one copy. On its own this almost never has an effect. Only together with one copy of C282Y can a little more iron build up."),
            ("Zwei Kopien H63D, selten etwas mehr Eisen", "Two copies of H63D, rarely a little more iron",
             "Du hast zwei Kopien. Bei wenigen Menschen mit diesem Typ steigen die Eisenwerte leicht an, Schäden sind sehr selten.",
             "You carry two copies. In a few people with this type the iron values rise slightly; damage is very rare."),
        ],
    ),
    "hbb-sickle": dict(
        title=("Sichelzell-Anlage: HbS", "Sickle cell trait: HbS"),
        gene="HBB",
        about=(
            "Hämoglobin trägt den Sauerstoff in den roten Blutkörperchen. Die Variante HbS verändert es so, dass die Zellen bei Sauerstoffmangel sichelförmig werden können. Mit einer Kopie ist man Trägerin oder Träger, mit zwei Kopien hat man die Sichelzellkrankheit.",
            "Haemoglobin carries oxygen in the red blood cells. The HbS variant changes it so that the cells can take on a sickle shape when oxygen is low. With one copy a person is a carrier; with two copies they have sickle cell disease.",
        ),
        background=(
            "HbS ist in Afrika, im Nahen Osten, in Indien und im Mittelmeerraum häufig, weil eine Kopie vor schwerer Malaria schützt. In Nordeuropa ist sie selten, und Chips melden seltene Varianten oft falsch.",
            "HbS is common in Africa, the Middle East, India and the Mediterranean, because one copy protects against severe malaria. In Northern Europe it is rare, and chips often misreport rare variants.",
        ),
        action=(
            "Lass ein Ergebnis mit HbS im Labor mit einer Hämoglobin-Analyse bestätigen, vor allem bei Kinderwunsch. Sind beide Eltern Träger, kann ein Kind die Sichelzellkrankheit erben.",
            "Have a result with HbS confirmed in a lab with a haemoglobin analysis, especially if you plan to have children. If both parents are carriers, a child can inherit sickle cell disease.",
        ),
        sources=[("GeneReviews: Sickle Cell Disease", "https://www.ncbi.nlm.nih.gov/books/NBK1377/")],
        results=[
            ("Übliche Form des Blutfarbstoff-Gens", "Usual form of the haemoglobin gene",
             "Du hast die Variante HbS nicht.",
             "You do not carry the HbS variant."),
            ("Wahrscheinlich Sichelzell-Anlage", "Probably sickle cell trait",
             "Du hast laut Rohdaten eine Kopie. Trägerinnen und Träger sind meist gesund. Weil Chips seltene Varianten oft falsch lesen, braucht das eine Bestätigung im Labor.",
             "According to the raw data you carry one copy. Carriers are usually healthy. Because chips often misread rare variants, this needs confirmation in a lab."),
            ("Zwei Kopien HbS: bitte im Labor prüfen", "Two copies of HbS: please check in a lab",
             "Laut Rohdaten hast du zwei Kopien. Das würde einer Sichelzellkrankheit entsprechen, die sich meist schon in der Kindheit zeigt. Ohne Beschwerden ist ein Lesefehler wahrscheinlicher.",
             "According to the raw data you carry two copies. That would mean sickle cell disease, which usually shows in childhood. Without symptoms, a reading error is more likely."),
        ],
    ),
    "serpina1-pi-s": dict(
        title=("Alpha-1-Antitrypsin: S-Variante", "Alpha-1 antitrypsin: S variant"),
        gene="SERPINA1",
        about=(
            "Alpha-1-Antitrypsin schützt die Lunge vor den eigenen Entzündungsenzymen. Die S-Variante senkt den Spiegel nur wenig. Wichtig wird sie zusammen mit der Z-Variante (siehe PiZ).",
            "Alpha-1 antitrypsin protects the lungs from the body's own inflammation enzymes. The S variant lowers the level only a little. It matters together with the Z variant (see PiZ).",
        ),
        background=(
            "Die S-Variante ist auf der Iberischen Halbinsel am häufigsten. Eine Kopie S und eine Kopie Z (PiSZ) ergeben einen mäßigen Mangel, der bei Raucherinnen und Rauchern die Lunge schädigen kann.",
            "The S variant is most common on the Iberian Peninsula. One copy of S and one copy of Z (PiSZ) cause a moderate deficiency that can harm the lungs of people who smoke.",
        ),
        action=(
            "Rauch nicht und schütze deine Lunge vor Staub und Dämpfen. Hast du eine S- und eine Z-Variante, lass den Alpha-1-Antitrypsin-Spiegel im Blut messen.",
            "Do not smoke and protect your lungs from dust and fumes. If you carry one S and one Z variant, have your alpha-1 antitrypsin level measured.",
        ),
        sources=[("GeneReviews: Alpha-1 Antitrypsin Deficiency", "https://www.ncbi.nlm.nih.gov/books/NBK1519/")],
        results=[
            ("Alpha-1-Antitrypsin: übliche Form an der S-Stelle", "Alpha-1 antitrypsin: usual form at the S position",
             "Du hast die S-Variante nicht.",
             "You do not carry the S variant."),
            ("Eine Kopie der S-Variante", "One copy of the S variant",
             "Du hast eine Kopie. Dein Spiegel ist kaum niedriger, das hat allein meist keine Folgen. Zusammen mit einer Z-Variante ist das anders.",
             "You carry one copy. Your level is hardly lower; on its own this usually has no effect. Together with a Z variant it is different."),
            ("Zwei Kopien der S-Variante", "Two copies of the S variant",
             "Du hast zwei Kopien (PiSS). Dein Spiegel ist leicht niedriger. Ein höheres Lungenrisiko ist dafür nicht belegt, Rauchen schadet aber immer.",
             "You carry two copies (PiSS). Your level is slightly lower. A higher lung risk has not been shown for this, but smoking always harms."),
        ],
    ),
    "bche-atypical": dict(
        title=("Narkose: Butyrylcholinesterase", "Anaesthesia: butyrylcholinesterase"),
        gene="BCHE",
        about=(
            "Das Enzym Butyrylcholinesterase baut zwei Mittel zur Muskelentspannung bei Narkosen schnell ab: Succinylcholin und Mivacurium. Die atypische Variante arbeitet kaum. Dann wirken diese Mittel viel länger.",
            "The enzyme butyrylcholinesterase quickly breaks down two muscle relaxants used in anaesthesia: succinylcholine and mivacurium. The atypical variant hardly works. These medicines then act much longer.",
        ),
        background=(
            "Mit zwei Kopien kann die Atemlähmung nach Succinylcholin statt Minuten mehrere Stunden dauern. Im Krankenhaus ist das gut beherrschbar, wenn das Team Bescheid weiß.",
            "With two copies, the breathing paralysis after succinylcholine can last several hours instead of minutes. In hospital this is easy to manage if the team knows.",
        ),
        action=(
            "Sag vor jeder Narkose, dass du die atypische Variante trägst. Ein Bluttest (Cholinesterase-Aktivität) kann das bestätigen.",
            "Before any anaesthesia, say that you carry the atypical variant. A blood test (cholinesterase activity) can confirm it.",
        ),
        sources=[("MedlinePlus Genetics: Pseudocholinesterase deficiency", "https://medlineplus.gov/genetics/condition/pseudocholinesterase-deficiency/")],
        results=[
            ("Narkosemittel werden wie üblich abgebaut (BCHE)", "Anaesthetics are broken down as usual (BCHE)",
             "Du hast die atypische Variante nicht. Narkosemittel wirken bei dir von dieser Stelle aus normal lang.",
             "You do not carry the atypical variant. From this position, anaesthesia medicines act for the normal time."),
            ("Eine Kopie der atypischen Variante", "One copy of the atypical variant",
             "Du hast eine Kopie. Succinylcholin und Mivacurium wirken bei dir vielleicht etwas länger, meist ohne Folgen.",
             "You carry one copy. Succinylcholine and mivacurium may act a little longer for you, usually without consequence."),
            ("Zwei Kopien: Narkosemittel wirken viel länger", "Two copies: anaesthesia medicines act much longer",
             "Du hast zwei Kopien. Succinylcholin und Mivacurium können bei dir stundenlang wirken. Das Narkoseteam muss das vorher wissen.",
             "You carry two copies. Succinylcholine and mivacurium can act for hours in you. The anaesthesia team must know beforehand."),
        ],
    ),
    "cyp2b6": dict(
        title=("Medikamentenabbau: CYP2B6", "Medicine breakdown: CYP2B6"),
        gene="CYP2B6",
        about=(
            "CYP2B6 baut unter anderem das HIV-Mittel Efavirenz, Methadon und das Rauchstopp-Mittel Bupropion ab. Die Variante 516T (Teil von *6 und *9) macht das Enzym langsamer.",
            "CYP2B6 breaks down, among others, the HIV medicine efavirenz, methadone and the smoking-cessation medicine bupropion. The 516T variant (part of *6 and *9) makes the enzyme slower.",
        ),
        background=(
            "Bei langsamem Abbau bleibt Efavirenz länger im Blut und macht häufiger Schwindel, Albträume und Konzentrationsprobleme. Die CPIC-Leitlinie empfiehlt dann eine niedrigere Dosis.",
            "With slow breakdown, efavirenz stays in the blood longer and more often causes dizziness, nightmares and trouble concentrating. The CPIC guideline then recommends a lower dose.",
        ),
        action=(
            "Zeig das Ergebnis, wenn du Efavirenz oder Methadon bekommen sollst. Ändere oder setze Medikamente nie selbst ab.",
            "Show the result if you are to receive efavirenz or methadone. Never change or stop a medicine on your own.",
        ),
        sources=[("CPIC-Leitlinie: Efavirenz und CYP2B6", "https://cpicpgx.org/guidelines/cpic-guideline-for-efavirenz-based-on-cyp2b6-genotype/")],
        results=[
            ("Normaler Abbau über CYP2B6", "Normal breakdown via CYP2B6",
             "Du hast die geprüfte Variante nicht. Dein Enzym arbeitet wahrscheinlich normal schnell.",
             "You do not carry the variant checked. Your enzyme probably works at normal speed."),
            ("Langsamerer Abbau über CYP2B6", "Slower breakdown via CYP2B6",
             "Du hast eine Kopie. Dein Enzym arbeitet wahrscheinlich etwas langsamer. Efavirenz bleibt dann länger im Blut.",
             "You carry one copy. Your enzyme probably works a little more slowly. Efavirenz then stays in the blood longer."),
            ("Deutlich langsamerer Abbau über CYP2B6", "Much slower breakdown via CYP2B6",
             "Du hast zwei Kopien. Dein Enzym arbeitet wahrscheinlich deutlich langsamer. Bei Efavirenz passt oft eine niedrigere Dosis.",
             "You carry two copies. Your enzyme probably works much more slowly. With efavirenz, a lower dose often suits."),
        ],
    ),
    "hla-b5701": dict(
        title=("Überempfindlichkeit: HLA-B*57:01", "Hypersensitivity: HLA-B*57:01"),
        gene="HLA-B",
        about=(
            "Die Gewebeform HLA-B*57:01 kann eine schwere Überempfindlichkeit gegen das HIV-Mittel Abacavir auslösen. Sie erhöht auch das Risiko für Leberschäden durch das Antibiotikum Flucloxacillin.",
            "The tissue type HLA-B*57:01 can trigger a severe hypersensitivity to the HIV medicine abacavir. It also raises the risk of liver injury from the antibiotic flucloxacillin.",
        ),
        background=(
            "Seit vor Abacavir auf HLA-B*57:01 getestet wird, ist die Überempfindlichkeit fast verschwunden. Der Marker in den Rohdaten zeigt die Gewebeform nur näherungsweise.",
            "Since people are tested for HLA-B*57:01 before abacavir, the hypersensitivity has almost disappeared. The marker in raw data shows the tissue type only approximately.",
        ),
        action=(
            "Erwähne das Ergebnis, wenn du Abacavir oder Flucloxacillin bekommen sollst. Vor Abacavir wird HLA-B*57:01 ohnehin im Labor getestet. Ändere oder setze Medikamente nie selbst ab.",
            "Mention the result if you are to receive abacavir or flucloxacillin. Before abacavir, HLA-B*57:01 is tested in a lab anyway. Never change or stop a medicine on your own.",
        ),
        sources=[("CPIC-Leitlinie: Abacavir und HLA-B", "https://cpicpgx.org/guidelines/guideline-for-abacavir-and-hla-b/")],
        results=[
            ("Übliche Form an der Stelle für HLA-B*57:01", "Usual form at the HLA-B*57:01 position",
             "Der Marker zeigt kein HLA-B*57:01.",
             "The marker shows no HLA-B*57:01."),
            ("Wahrscheinlich HLA-B*57:01", "Probably HLA-B*57:01",
             "Der Marker weist auf eine Kopie von HLA-B*57:01 hin. Abacavir solltest du dann nicht bekommen, und Flucloxacillin belastet die Leber eher.",
             "The marker points to one copy of HLA-B*57:01. You should then not receive abacavir, and flucloxacillin is more likely to strain the liver."),
            ("Wahrscheinlich HLA-B*57:01, zwei Kopien", "Probably HLA-B*57:01, two copies",
             "Der Marker weist auf zwei Kopien von HLA-B*57:01 hin. Abacavir solltest du dann nicht bekommen, und Flucloxacillin belastet die Leber eher.",
             "The marker points to two copies of HLA-B*57:01. You should then not receive abacavir, and flucloxacillin is more likely to strain the liver."),
        ],
    ),
    "nat2": dict(
        title=("Medikamentenabbau: NAT2", "Medicine breakdown: NAT2"),
        gene="NAT2",
        about=(
            "Das Leberenzym NAT2 macht einige Medikamente unwirksam, indem es eine kleine Gruppe anhängt. Dazu gehören das Tuberkulose-Mittel Isoniazid, das Blutdruckmittel Hydralazin und Sulfasalazin gegen Darm- und Gelenkentzündungen. Wer zwei langsame Varianten hat, ist ein langsamer Acetylierer.",
            "The liver enzyme NAT2 switches off some medicines by attaching a small group. These include the tuberculosis medicine isoniazid, the blood pressure medicine hydralazine and sulfasalazine for bowel and joint inflammation. People with two slow variants are slow acetylators.",
        ),
        background=(
            "In Europa ist etwa jeder zweite Mensch ein langsamer Acetylierer, in Ostasien nur etwa jeder zehnte. Bei langsamem Abbau bleiben diese Mittel länger im Blut; Isoniazid schädigt dann häufiger Leber und Nerven.",
            "In Europe about one in two people is a slow acetylator, in East Asia only about one in ten. With slow breakdown these medicines stay in the blood longer; isoniazid then more often harms the liver and nerves.",
        ),
        action=(
            "Zeig das Ergebnis, wenn du Isoniazid, Hydralazin oder Sulfasalazin bekommen sollst. Ändere oder setze Medikamente nie selbst ab.",
            "Show the result if you are to receive isoniazid, hydralazine or sulfasalazine. Never change or stop a medicine on your own.",
        ),
        results=[
            ("Schneller Acetylierer (NAT2)", "Fast acetylator (NAT2)",
             "Du hast keine der vier geprüften Langsam-Varianten. Dein Enzym arbeitet wahrscheinlich schnell.",
             "You carry none of the four slow variants checked. Your enzyme probably works fast."),
            ("Mittlerer Acetylierer (NAT2)", "Intermediate acetylator (NAT2)",
             "Du hast eine Langsam-Variante. Dein Enzym arbeitet wahrscheinlich mittelschnell.",
             "You carry one slow variant. Your enzyme probably works at medium speed."),
            ("Langsamer Acetylierer (NAT2)", "Slow acetylator (NAT2)",
             "Du hast zwei Langsam-Varianten. Dein Enzym arbeitet wahrscheinlich langsam. Isoniazid, Hydralazin und Sulfasalazin bleiben dann länger im Blut und machen häufiger Nebenwirkungen.",
             "You carry two slow variants. Your enzyme probably works slowly. Isoniazid, hydralazine and sulfasalazine then stay in the blood longer and more often cause side effects."),
            ("Wahrscheinlich langsamer Acetylierer (NAT2)", "Probably slow acetylator (NAT2)",
             "Du hast mehr als zwei Langsam-Varianten. Einige liegen dann wohl auf derselben Genkopie. Wahrscheinlich bist du ein langsamer Acetylierer.",
             "You carry more than two slow variants, so some probably sit on the same gene copy. You are probably a slow acetylator."),
        ],
    ),
}
