"""Plain-language texts for the rules added in catalog 2.0.0.

Blood group, G6PD, APOL1, AR and IFNL3, and three medicine types that join
several genes the way the CPIC guidelines do: the DPYD activity score, the
CYP3A5 type from *3 and *6, and warfarin sensitivity from VKORC1 and CYP2C9.

Same layout as traits_health.py. Positions, alleles and frequencies were
checked against Ensembl (GRCh38 and GRCh37) and gnomAD genomes on
December 13, 2026; see docs/catalogs.md. Genes on the X chromosome speak of
"X copies", so the texts fit one copy in men and two in women.
"""

TRAITS = {
    "abo": dict(
        title=("Blutgruppe im AB0-System", "Blood group in the AB0 system"),
        gene="ABO",
        about=(
            "Die Blutgruppe zeigt, welche Zuckerketten auf deinen roten Blutkörperchen sitzen. Das Gen ABO hat drei Hauptformen: A, B und 0. Aus deinen zwei Kopien ergibt sich die Blutgruppe A, B, AB oder 0.",
            "Your blood group shows which sugar chains sit on your red blood cells. The gene ABO has three main forms: A, B and 0. Your two copies give the blood group A, B, AB or 0.",
        ),
        background=(
            "Die Form 0 entsteht durch eine winzige Lücke im Gen, die das Enzym ausschaltet. B unterscheidet sich von A an wenigen Stellen. A und B setzen sich gegen 0 durch: Wer A und 0 trägt, hat Blutgruppe A.",
            "The form 0 comes from a tiny gap in the gene that switches the enzyme off. B differs from A at a few positions. A and B win over 0: someone who carries A and 0 has blood group A.",
        ),
        action=(
            "Nichts zu tun. Für eine Bluttransfusion zählt immer nur die Blutgruppe aus dem Labor. Den Rhesusfaktor zeigt diese Datei nicht.",
            "Nothing to do. For a blood transfusion only the blood group from the lab counts. This file does not show the Rhesus factor.",
        ),
        sources=[
            ("Yamamoto et al. 1990, Nature", "https://pubmed.ncbi.nlm.nih.gov/2333095/"),
            ("ISBT: Blutgruppen-Terminologie", "https://www.isbtweb.org/isbt-working-parties/rcibgt.html"),
        ],
        results=[
            ("Wahrscheinlich Blutgruppe 0", "Probably blood group 0",
             "Du hast zwei Kopien der Form 0. Deine Blutgruppe ist wahrscheinlich 0.",
             "You carry two copies of the form 0. Your blood group is probably 0."),
            ("Wahrscheinlich Blutgruppe A", "Probably blood group A",
             "Du hast mindestens eine Kopie der Form A und keine B. Deine Blutgruppe ist wahrscheinlich A.",
             "You carry at least one copy of the form A and no B. Your blood group is probably A."),
            ("Wahrscheinlich Blutgruppe B", "Probably blood group B",
             "Du hast mindestens eine Kopie der Form B und keine A. Deine Blutgruppe ist wahrscheinlich B.",
             "You carry at least one copy of the form B and no A. Your blood group is probably B."),
            ("Wahrscheinlich Blutgruppe AB", "Probably blood group AB",
             "Du hast je eine Kopie der Formen A und B. AB ist die seltenste Blutgruppe.",
             "You carry one copy each of the forms A and B. AB is the rarest blood group."),
        ],
    ),
    "g6pd": dict(
        title=("Rote Blutkörperchen und Medikamente: G6PD", "Red blood cells and medicines: G6PD"),
        gene="G6PD",
        about=(
            "Das Enzym G6PD schützt die roten Blutkörperchen vor Schäden. Das Gen liegt auf dem X-Chromosom: Männer haben eine Kopie, Frauen zwei. Geprüft werden die zwei häufigsten Varianten, die das Enzym schwächen.",
            "The enzyme G6PD protects the red blood cells from damage. The gene sits on the X chromosome: men have one copy, women two. The two most common variants that weaken the enzyme are checked.",
        ),
        background=(
            "Bei G6PD-Mangel können bestimmte Medikamente, Saubohnen oder schwere Infekte rote Blutkörperchen zerstören. Weltweit haben etwa 400 Millionen Menschen diesen Mangel, vor allem mit Vorfahren aus Afrika, dem Mittelmeerraum und Asien. Er hat sich dort gehalten, weil er etwas vor Malaria schützt.",
            "With G6PD deficiency, certain medicines, fava beans or severe infections can destroy red blood cells. About 400 million people worldwide have this deficiency, mostly with ancestors from Africa, the Mediterranean and Asia. It persisted there because it protects somewhat against malaria.",
        ),
        action=(
            "Ohne gefundene Variante ist nichts zu tun. Mit einer Variante: Lass die G6PD-Aktivität im Blut messen und zeig das Ergebnis vor neuen Medikamenten.",
            "Without a variant found there is nothing to do. With a variant: have the G6PD activity measured in the blood and show the result before new medicines.",
        ),
        sources=[
            ("CPIC-Leitlinie: G6PD", "https://cpicpgx.org/guidelines/cpic-guideline-for-g6pd/"),
            ("MedlinePlus: G6PD-Mangel", "https://medlineplus.gov/genetics/condition/glucose-6-phosphate-dehydrogenase-deficiency/"),
        ],
        results=[
            ("Kein Hinweis auf G6PD-Mangel", "No sign of G6PD deficiency",
             "Du hast an den zwei geprüften Stellen die übliche Form. Seltenere G6PD-Varianten prüft diese Auswertung nicht.",
             "You carry the usual form at the two positions checked. Rarer G6PD variants are not checked here."),
            ("Eine X-Kopie mit G6PD-Mangel-Variante", "One X copy with a G6PD deficiency variant",
             "Eine deiner beiden X-Kopien trägt eine Mangel-Variante. Die Aktivität schwankt dann stark, von fast normal bis deutlich verringert. Ein Bluttest zeigt, wie viel Enzym du hast.",
             "One of your two X copies carries a deficiency variant. The activity then varies a lot, from almost normal to clearly reduced. A blood test shows how much enzyme you have."),
            ("Deutlich weniger G6PD-Aktivität wahrscheinlich", "Clearly lower G6PD activity likely",
             "Alle deine X-Kopien tragen eine Mangel-Variante. Dann ist die G6PD-Aktivität meist deutlich verringert, und einige Medikamente sowie Saubohnen können rote Blutkörperchen zerstören.",
             "All your X copies carry a deficiency variant. The G6PD activity is then usually clearly reduced, and some medicines as well as fava beans can destroy red blood cells."),
        ],
    ),
    "apol1": dict(
        title=("Nieren-Risiko: APOL1 G1 und G2", "Kidney risk: APOL1 G1 and G2"),
        gene="APOL1",
        about=(
            "APOL1 bildet ein Eiweiß im Blut, das vor einem Parasiten aus Afrika schützt. Zwei Varianten, G1 und G2, verstärken diesen Schutz, können aber die Nieren belasten.",
            "APOL1 makes a protein in the blood that protects against a parasite from Africa. Two variants, G1 and G2, strengthen this protection but can strain the kidneys.",
        ),
        background=(
            "Wer zwei Risikovarianten hat, bekommt mehrere Nierenerkrankungen deutlich häufiger, zum Beispiel bei Bluthochdruck. Trotzdem bleiben die meisten Menschen mit zwei Varianten gesund. G1 und G2 kommen fast nur bei Menschen mit Vorfahren aus West- und Zentralafrika vor.",
            "People with two risk variants get several kidney diseases clearly more often, for example with high blood pressure. Still, most people with two variants stay healthy. G1 and G2 occur almost only in people with ancestors from West and Central Africa.",
        ),
        action=(
            "Mit zwei Risikovarianten: Lass bei der Vorsorge Nierenwerte und Eiweiß im Urin messen und achte auf deinen Blutdruck. Sonst ist nichts zu tun.",
            "With two risk variants: have kidney values and protein in the urine measured at check-ups and watch your blood pressure. Otherwise there is nothing to do.",
        ),
        sources=[
            ("Genovese et al. 2010, Science", "https://pubmed.ncbi.nlm.nih.gov/20647424/"),
            ("Friedman & Pollak 2021, CJASN", "https://pubmed.ncbi.nlm.nih.gov/32616495/"),
        ],
        results=[
            ("Keine APOL1-Risikovariante", "No APOL1 risk variant",
             "Du hast weder G1 noch G2. Dein Nieren-Risiko ist durch APOL1 nicht erhöht.",
             "You carry neither G1 nor G2. Your kidney risk is not raised by APOL1."),
            ("Eine APOL1-Risikovariante", "One APOL1 risk variant",
             "Du hast eine Risikovariante. Eine Kopie erhöht das Nieren-Risiko kaum.",
             "You carry one risk variant. One copy hardly raises the kidney risk."),
            ("Zwei APOL1-Risikovarianten", "Two APOL1 risk variants",
             "Du hast zwei Risikovarianten. Damit sind einige Nierenerkrankungen deutlich häufiger, auch wenn die meisten Menschen mit diesem Ergebnis gesund bleiben.",
             "You carry two risk variants. Some kidney diseases are then clearly more common, even though most people with this result stay healthy."),
        ],
    ),
    "ar-hair-loss": dict(
        title=("Erblicher Haarausfall: AR", "Hereditary hair loss: AR"),
        gene="AR",
        about=(
            "Das Gen AR bildet den Empfänger für männliche Hormone. An der Haarwurzel bestimmt er mit, ob Haare unter dem Einfluss dieser Hormone dünner werden.",
            "The gene AR makes the receptor for male hormones. At the hair root it helps decide whether hair grows thinner under these hormones.",
        ),
        background=(
            "Bis zum Alter von 50 hat etwa jeder zweite Mann erblichen Haarausfall. AR liegt auf dem X-Chromosom, das Männer von der Mutter erben. Viele weitere Gene, auch vom Vater, wirken mit.",
            "By the age of 50, about every second man has hereditary hair loss. AR sits on the X chromosome, which men inherit from their mother. Many other genes, including the father's, play a part.",
        ),
        action=(
            "Nichts zu tun. Wenn dich Haarausfall stört, erklärt eine Hautärztin oder ein Hautarzt die Behandlungen. Sie wirken am besten, wenn sie früh beginnen.",
            "Nothing to do. If hair loss bothers you, a dermatologist can explain the treatments. They work best when started early.",
        ),
        sources=[
            ("Hillmer et al. 2005, Am J Hum Genet", "https://pubmed.ncbi.nlm.nih.gov/15902657/"),
        ],
        conclusions=[
            ("Keine X-Kopie mit dem Allel G an rs6152 (AR)", "No X copy with the G allele at rs6152 (AR)"),
            ("Eine von zwei X-Kopien mit dem Allel G an rs6152 (AR)", "One of two X copies with the G allele at rs6152 (AR)"),
            ("Alle X-Kopien mit dem Allel G an rs6152 (AR)", "All X copies with the G allele at rs6152 (AR)"),
        ],
        effect=dict(allele="G", confidence="moderate", clinical=False),
        results=[
            ("Seltenere Form von AR, weniger Neigung zu Haarausfall", "Rarer form of AR, less tendency to hair loss",
             "Du trägst an dieser Stelle die seltenere Form. Sie geht mit etwas weniger erblichem Haarausfall einher. Andere Gene wirken trotzdem mit.",
             "You carry the rarer form at this position. It comes with somewhat less hereditary hair loss. Other genes still play a part."),
            ("Eine X-Kopie mit der häufigen Haarausfall-Form", "One X copy with the common hair-loss form",
             "Eine deiner beiden X-Kopien trägt die Form, die bei Männern mit erblichem Haarausfall verbunden ist. Bei Frauen ist der Einfluss gering.",
             "One of your two X copies carries the form linked to hereditary hair loss in men. In women the effect is small."),
            ("Häufige Haarausfall-Form von AR", "Common hair-loss form of AR",
             "Alle deine X-Kopien tragen die Form, die mit erblichem Haarausfall bei Männern verbunden ist. In Europa trifft das auf die meisten Männer zu. Ob und wann Haare ausfallen, hängt von vielen weiteren Genen ab.",
             "All your X copies carry the form linked to hereditary hair loss in men. In Europe this applies to most men. Whether and when hair falls out depends on many other genes."),
        ],
    ),
    "ifnl3": dict(
        title=("Hepatitis C ausheilen: IFNL3", "Clearing hepatitis C: IFNL3"),
        gene="IFNL3",
        about=(
            "Das Gen IFNL3 bildet einen Botenstoff, der Viren in der Leber bekämpft. Eine Stelle davor zeigt, wie gut der Körper mit dem Hepatitis-C-Virus fertig wird.",
            "The gene IFNL3 makes a messenger that fights viruses in the liver. A position in front of it shows how well the body copes with the hepatitis C virus.",
        ),
        background=(
            "Ein Teil der Menschen heilt eine Hepatitis C ohne Behandlung aus. Mit dem Typ CC gelingt das deutlich häufiger. Früher bestimmte der Typ auch die Dauer einer Interferon-Behandlung; heutige Tabletten heilen fast alle, unabhängig vom Typ.",
            "Some people clear hepatitis C without treatment. With the type CC this succeeds clearly more often. In the past the type also decided how long interferon treatment lasted; today's tablets cure almost everyone, whatever the type.",
        ),
        action=(
            "Meist nichts zu tun. Nur wenn eine Hepatitis-C-Behandlung mit Interferon geplant ist, zeig das Ergebnis dem Behandlungsteam.",
            "Usually nothing to do. Only if hepatitis C treatment with interferon is planned, show the result to the care team.",
        ),
        sources=[
            ("CPIC-Leitlinie: Interferon und IFNL3", "https://cpicpgx.org/guidelines/guideline-for-peg-interferon-alpha-based-regimens-and-ifnl3/"),
            ("Thomas et al. 2009, Nature", "https://pubmed.ncbi.nlm.nih.gov/19759533/"),
        ],
        conclusions=[
            ("IFNL3 rs12979860: CC, der günstige Typ", "IFNL3 rs12979860: CC, the favourable type"),
            ("IFNL3 rs12979860: CT", "IFNL3 rs12979860: CT"),
            ("IFNL3 rs12979860: TT", "IFNL3 rs12979860: TT"),
        ],
        effect=dict(allele="T", confidence="high", clinical=True),
        results=[
            ("Günstiger IFNL3-Typ (CC)", "Favourable IFNL3 type (CC)",
             "Du hast zweimal C. Menschen mit diesem Typ heilen Hepatitis C öfter von selbst aus und sprachen besser auf die frühere Interferon-Therapie an.",
             "You carry C twice. People with this type clear hepatitis C on their own more often and responded better to the former interferon therapy."),
            ("Mittlerer IFNL3-Typ (CT)", "Intermediate IFNL3 type (CT)",
             "Du hast je einmal C und T. Hepatitis C heilt bei diesem Typ seltener von selbst aus als bei CC.",
             "You carry C once and T once. With this type, hepatitis C clears on its own less often than with CC."),
            ("Weniger günstiger IFNL3-Typ (TT)", "Less favourable IFNL3 type (TT)",
             "Du hast zweimal T. Hepatitis C heilt bei diesem Typ seltener von selbst aus. Die heutigen Tabletten gegen Hepatitis C wirken trotzdem sehr gut.",
             "You carry T twice. With this type, hepatitis C clears on its own less often. Today's tablets against hepatitis C still work very well."),
        ],
    ),
    "dpyd": dict(
        title=("DPD-Aktivität: vier Varianten zusammen", "DPD activity: four variants together"),
        gene="DPYD",
        about=(
            "Das Enzym DPD baut die Krebsmedikamente 5-FU und Capecitabin ab. Vier bekannte Varianten im Gen DPYD schwächen es. Zusammen ergeben sie einen Aktivitätswert von 0 bis 2.",
            "The enzyme DPD breaks down the cancer medicines 5-FU and capecitabine. Four known variants in the gene DPYD weaken it. Together they give an activity score from 0 to 2.",
        ),
        background=(
            "Ein Wert von 2 heißt volle Aktivität. Jede schwere Variante zieht 1 ab, jede leichte 0,5. Europäische Behörden empfehlen seit 2020, vor einer Behandlung auf DPD-Mangel zu testen, weil zu langsamer Abbau lebensgefährlich sein kann.",
            "A score of 2 means full activity. Each severe variant takes off 1, each mild one 0.5. European regulators have recommended testing for DPD deficiency before treatment since 2020, because breakdown that is too slow can be life-threatening.",
        ),
        action=(
            "Nur wichtig, wenn eine Chemotherapie mit 5-FU, Capecitabin oder Tegafur geplant ist. Dann zeig das Ergebnis dem Behandlungsteam vor Beginn.",
            "This matters only if chemotherapy with 5-FU, capecitabine or tegafur is planned. Then show the result to the care team before it starts.",
        ),
        results=[
            ("Üblicher DPD-Abbau (Aktivitätswert 2)", "Usual DPD breakdown (activity score 2)",
             "Du hast keine der vier Varianten, auf die europäische Labore vor einer Chemotherapie testen. Dein DPD baut 5-FU und Capecitabin wahrscheinlich normal ab.",
             "You carry none of the four variants that European labs test for before chemotherapy. Your DPD probably breaks down 5-FU and capecitabine normally."),
            ("Etwas langsamerer DPD-Abbau (Aktivitätswert 1,5)", "Somewhat slower DPD breakdown (activity score 1.5)",
             "Du hast eine Kopie einer leichten Variante. Leitlinien empfehlen dann, mit der halben Dosis zu beginnen und nach Verträglichkeit zu steigern.",
             "You carry one copy of a mild variant. Guidelines then recommend starting at half the dose and raising it as tolerated."),
            ("Langsamerer DPD-Abbau (Aktivitätswert 1)", "Slower DPD breakdown (activity score 1)",
             "Dein DPD arbeitet etwa halb so stark. Leitlinien empfehlen dann, mit der halben Dosis zu beginnen.",
             "Your DPD works at about half strength. Guidelines then recommend starting at half the dose."),
            ("Deutlich langsamerer DPD-Abbau (Aktivitätswert 0,5)", "Much slower DPD breakdown (activity score 0.5)",
             "Dein DPD arbeitet nur noch schwach. Leitlinien raten dann von 5-FU und Capecitabin ab oder nur zu einer stark verringerten Dosis mit Messung des Blutspiegels.",
             "Your DPD works only weakly. Guidelines then advise against 5-FU and capecitabine, or only a much lower dose with blood level checks."),
            ("Kaum DPD-Abbau (Aktivitätswert 0)", "Hardly any DPD breakdown (activity score 0)",
             "Dein Körper kann 5-FU und Capecitabin kaum abbauen. Diese Mittel sollten dann nicht gegeben werden.",
             "Your body can hardly break down 5-FU and capecitabine. These medicines should then not be given."),
        ],
    ),
    "cyp3a5": dict(
        title=("CYP3A5-Typ: *3 und *6 zusammen", "CYP3A5 type: *3 and *6 together"),
        gene="CYP3A5",
        about=(
            "CYP3A5 baut Tacrolimus und einige andere Medikamente ab. Zwei Varianten schalten eine Genkopie aus: *3, in Europa sehr häufig, und *6, vor allem in Afrika.",
            "CYP3A5 breaks down tacrolimus and some other medicines. Two variants switch off a gene copy: *3, very common in Europe, and *6, mostly in Africa.",
        ),
        background=(
            "Die meisten Europäer bilden kein CYP3A5, die meisten Menschen in Afrika schon. *6 kommt fast nur bei Menschen mit afrikanischen Vorfahren vor. Ohne diese Stelle würden manche als Bildner gelten, die keine sind.",
            "Most Europeans make no CYP3A5, while most people in Africa do. *6 occurs almost only in people with African ancestors. Without this position, some people would count as makers who are not.",
        ),
        action=(
            "Nur wichtig, wenn du Tacrolimus bekommst. Dann zeig das Ergebnis dem Transplantationsteam; die Dosis wird dort ohnehin über den Blutspiegel eingestellt.",
            "This matters only if you take tacrolimus. Then show the result to the transplant team; they adjust the dose by blood levels anyway.",
        ),
        results=[
            ("Du bildest CYP3A5", "You make CYP3A5",
             "Beide Genkopien funktionieren. Tacrolimus wird schneller abgebaut; Leitlinien empfehlen eine höhere Anfangsdosis, die dann über den Blutspiegel angepasst wird.",
             "Both gene copies work. Tacrolimus is broken down faster; guidelines recommend a higher starting dose, which is then adjusted by blood levels."),
            ("Du bildest CYP3A5 teilweise", "You make some CYP3A5",
             "Eine Genkopie funktioniert. Auch das reicht, um Tacrolimus schneller abzubauen; Leitlinien empfehlen dann ebenfalls eine höhere Anfangsdosis.",
             "One gene copy works. That is enough to break down tacrolimus faster; guidelines then also recommend a higher starting dose."),
            ("Du bildest kein CYP3A5", "You make no CYP3A5",
             "Keine deiner Genkopien bildet CYP3A5, wie bei den meisten Menschen in Europa. Tacrolimus wird in der üblichen Dosis begonnen.",
             "None of your gene copies makes CYP3A5, like most people in Europe. Tacrolimus is started at the usual dose."),
        ],
    ),
    "warfarin": dict(
        title=("Warfarin-Empfindlichkeit: VKORC1 und CYP2C9 zusammen", "Warfarin sensitivity: VKORC1 and CYP2C9 together"),
        gene="VKORC1, CYP2C9",
        about=(
            "Wie viel Warfarin jemand braucht, hängt vor allem von zwei Genen ab: VKORC1 ist das Ziel des Medikaments, CYP2C9 baut es ab. Die US-Zulassung von Warfarin ordnet beide zusammen drei Dosisbereichen zu.",
            "How much warfarin someone needs depends mainly on two genes: VKORC1 is the medicine's target, CYP2C9 breaks it down. The US label of warfarin assigns both together to three dose ranges.",
        ),
        background=(
            "In Deutschland und Österreich wird statt Warfarin meist Phenprocoumon (Marcumar) gegeben; dafür zählt vor allem VKORC1, das eigene Ergebnis dazu. Neuere Blutverdünner wie Apixaban hängen nicht von diesen Genen ab.",
            "In Germany and Austria, phenprocoumon is usually given instead of warfarin; for it mainly VKORC1 counts, which has its own result. Newer blood thinners such as apixaban do not depend on these genes.",
        ),
        action=(
            "Nur wichtig, wenn du Warfarin bekommen sollst. Dann zeig das Ergebnis vor Beginn; die Dosis wird ohnehin über den INR-Wert eingestellt.",
            "This matters only if you are to take warfarin. Then show the result before it starts; the dose is adjusted by the INR value anyway.",
        ),
        results=[
            ("Übliche Empfindlichkeit für Warfarin", "Usual sensitivity to warfarin",
             "Dein VKORC1- und CYP2C9-Typ passt zur üblichen Startdosis von Warfarin.",
             "Your VKORC1 and CYP2C9 type fits the usual starting dose of warfarin."),
            ("Erhöhte Empfindlichkeit für Warfarin", "Increased sensitivity to warfarin",
             "Dein VKORC1- und CYP2C9-Typ spricht für eine niedrigere Startdosis von Warfarin. Die Dosis wird dann über den INR-Wert eingestellt.",
             "Your VKORC1 and CYP2C9 type points to a lower starting dose of warfarin. The dose is then adjusted by the INR value."),
            ("Deutlich erhöhte Empfindlichkeit für Warfarin", "Much increased sensitivity to warfarin",
             "Dein VKORC1- und CYP2C9-Typ spricht für eine deutlich niedrigere Startdosis von Warfarin. Ohne Anpassung steigt das Blutungsrisiko.",
             "Your VKORC1 and CYP2C9 type points to a clearly lower starting dose of warfarin. Without adjustment the bleeding risk rises."),
        ],
    ),
}
