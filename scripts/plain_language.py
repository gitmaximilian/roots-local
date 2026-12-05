"""Adds the plain-language texts to the starter catalog.

Every rule gets `plain.about` (what the topic is, in everyday words) and
`plain.action` (what a person can do). Effect-allele rules get
`effect.plain` for zero, one and two copies; outcome rules get
`outcomes[].plain`. German goes into catalog/starter.json, English into
catalog/result-strings.json, keyed by the German text like every other
catalog string.

Run from the repository root: python3 scripts/plain_language.py
"""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Shared sentences.
DOC_DE = "Wenn du dieses Medikament bekommst oder bekommen sollst, zeig das Ergebnis deiner Ärztin, deinem Arzt oder in der Apotheke. Sie können es mit einem Labortest bestätigen. Ändere oder setze Medikamente nie selbst ab."
DOC_EN = "If you take or are about to take this medicine, show the result to your doctor or pharmacist. They can confirm it with a lab test. Never change or stop a medicine on your own."
CURIOUS_DE = "Nichts zu tun. Das ist ein Ergebnis zum Neugierigsein."
CURIOUS_EN = "Nothing to do. This result is just for curiosity."
NOT_SEEN_DE = "Die untersuchte Variante hast du nicht. Andere, hier nicht geprüfte Varianten können trotzdem eine Rolle spielen."
NOT_SEEN_EN = "You do not carry the variant that was checked. Other variants not checked here can still play a role."

# id: (about_de, about_en, action_de, action_en, effect copies [(de, en) x3] or None)
TEXTS = {
    "lactase": (
        "Ob dein Körper als Erwachsener Milchzucker (Laktose) gut verdauen kann.",
        "Whether your body can still digest milk sugar (lactose) as an adult.",
        "Richte dich nach deinem Bauch, nicht nach dem Test: Wenn du nach Milch Blähungen oder Durchfall bekommst, probier laktosefreie Produkte. Bei anhaltenden Beschwerden kann ein Atemtest in der Arztpraxis klären, ob eine Laktoseintoleranz vorliegt.",
        "Go by how you feel, not by the test: if milk gives you bloating or diarrhoea, try lactose-free products. If the symptoms persist, a breath test at a doctor's office can show whether you are lactose intolerant.",
        None,
    ),
    "earwax": (
        "Ob dein Ohrenschmalz eher trocken und krümelig oder eher feucht und klebrig ist. Dasselbe Gen beeinflusst auch, wie stark die Achseln riechen.",
        "Whether your earwax tends to be dry and flaky or wet and sticky. The same gene also affects how strongly your armpits smell.",
        CURIOUS_DE,
        CURIOUS_EN,
        None,
    ),
    "actn3": (
        "Ein Eiweiß in den schnellen Muskelfasern, die bei Sprints und Kraft gebraucht werden. Viele Menschen bilden es nicht, ohne dass das im Alltag auffällt.",
        "A protein in the fast muscle fibres used for sprinting and strength. Many people do not make it, and it makes no difference in daily life.",
        "Nichts zu tun. Training, Übung und Freude am Sport wiegen viel mehr als diese eine Variante. Sie sagt nicht voraus, welche Sportart zu dir passt.",
        "Nothing to do. Training, practice and enjoying a sport matter far more than this one variant. It does not predict which sport suits you.",
        None,
    ),
    "bitter": (
        "Wie bitter dir bestimmte Stoffe schmecken, zum Beispiel in Rosenkohl, Brokkoli oder Grapefruit.",
        "How bitter certain substances taste to you, for example in Brussels sprouts, broccoli or grapefruit.",
        CURIOUS_DE,
        CURIOUS_EN,
        None,
    ),
    "cilantro": (
        "Warum Koriander für manche Menschen nach Seife schmeckt. Ein Teil davon ist erblich, das meiste nicht.",
        "Why coriander (cilantro) tastes like soap to some people. A small part of this is inherited, most of it is not.",
        "Nichts zu tun. Ob du Koriander magst, weißt du am besten selbst.",
        "Nothing to do. You know best whether you like coriander.",
        None,
    ),
    "alcohol": (
        "Wie gut dein Körper ein giftiges Abbauprodukt von Alkohol (Acetaldehyd) beseitigt. Wenn das langsam geht, wird das Gesicht nach Alkohol rot.",
        "How well your body clears a toxic breakdown product of alcohol (acetaldehyde). If this is slow, the face turns red after drinking.",
        "Wenn du nach Alkohol rot wirst, nimm das als Warnzeichen: Bei Menschen mit dieser Variante ist Alkohol für Speiseröhre und Magen besonders schädlich. Wenig oder gar kein Alkohol ist dann die beste Wahl.",
        "If your face turns red after drinking, take it as a warning sign: for people with this variant, alcohol is especially harmful to the gullet and stomach. Little or no alcohol is the best choice then.",
        [
            ("Du hast die Variante nicht. Ein rotes Gesicht nach Alkohol ist von hier aus nicht zu erwarten.", "You do not carry the variant. A red face after drinking is not expected from this."),
            ("Du hast eine Kopie. Dein Körper baut das Abbauprodukt von Alkohol langsamer ab, oft wird das Gesicht nach Alkohol rot.", "You carry one copy. Your body clears the breakdown product of alcohol more slowly, and your face often turns red after drinking."),
            ("Du hast zwei Kopien. Dein Körper kann das Abbauprodukt von Alkohol kaum abbauen. Schon wenig Alkohol führt meist zu starker Rötung und Unwohlsein.", "You carry two copies. Your body can hardly clear the breakdown product of alcohol. Even a little alcohol usually causes strong flushing and feeling unwell."),
        ],
    ),
    "caffeine": (
        "Wie schnell deine Leber Koffein abbaut. Bei schnellem Abbau wirkt Kaffee kürzer.",
        "How quickly your liver breaks down caffeine. With fast breakdown, coffee wears off sooner.",
        "Achte darauf, wie Kaffee bei dir wirkt: Wenn du schlecht schläfst, trink ihn früher am Tag oder weniger. Diese eine Variante sagt das nicht zuverlässig voraus.",
        "Notice how coffee affects you: if you sleep badly, drink it earlier in the day or have less. This one variant does not predict it reliably.",
        None,
    ),
    "eye": (
        "Eine Stelle, die stark mitbestimmt, ob Augen blau oder braun werden.",
        "A position that strongly influences whether eyes are blue or brown.",
        CURIOUS_DE,
        CURIOUS_EN,
        None,
    ),
    "diabetes": (
        "Eine häufige Erbanlage, die das Risiko für Typ-2-Diabetes (Zuckerkrankheit im Erwachsenenalter) etwas erhöhen kann.",
        "A common inherited variant that can slightly raise the risk of type 2 diabetes (adult-onset diabetes).",
        "Unabhängig vom Ergebnis senken Bewegung, ein gesundes Gewicht und ausgewogenes Essen das Risiko am stärksten. Beim Hausarzt kann der Blutzucker (HbA1c) gemessen werden, das sagt viel mehr als dieser Test.",
        "Whatever the result, exercise, a healthy weight and a balanced diet lower the risk the most. Your doctor can measure your blood sugar (HbA1c), which says much more than this test.",
        [
            ("Du hast die Risikovariante nicht. Dein Diabetes-Risiko hängt trotzdem vor allem von Lebensstil und anderen Genen ab.", "You do not carry the risk variant. Your diabetes risk still depends mainly on lifestyle and other genes."),
            ("Du hast eine Kopie der Risikovariante. Das erhöht das Risiko etwas, die meisten Träger bekommen trotzdem keinen Diabetes.", "You carry one copy of the risk variant. This raises the risk a little; most carriers never get diabetes."),
            ("Du hast zwei Kopien der Risikovariante. Das Risiko ist im Mittel moderat erhöht. Lebensstil wiegt aber stärker als diese Variante.", "You carry two copies of the risk variant. On average the risk is moderately raised, but lifestyle matters more than this variant."),
        ],
    ),
    "iron": (
        "Eine Erbanlage, die dazu führen kann, dass der Körper zu viel Eisen aufnimmt und speichert (Hämochromatose).",
        "An inherited variant that can make the body absorb and store too much iron (haemochromatosis).",
        "Bei zwei Kopien: Lass beim Hausarzt deine Eisenwerte (Ferritin und Transferrinsättigung) messen. Zu viel Eisen lässt sich gut behandeln. Bei einer Kopie ist meist nichts zu tun. Nimm Eisenpräparate nur nach ärztlichem Rat.",
        "With two copies: ask your doctor to measure your iron levels (ferritin and transferrin saturation). Iron overload is easy to treat. With one copy there is usually nothing to do. Only take iron supplements on medical advice.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Du bist Trägerin oder Träger, das allein führt fast nie zu Eisenüberladung.", "You carry one copy. You are a carrier, which on its own almost never causes iron overload."),
            ("Du hast zwei Kopien. Das ist die häufigste erbliche Ursache für Eisenüberladung, auch wenn viele Betroffene keine Beschwerden bekommen.", "You carry two copies. This is the most common inherited cause of iron overload, although many people never get symptoms."),
        ],
    ),
    "slco": (
        "Wie gut die Leber bestimmte Cholesterinsenker (Statine, vor allem Simvastatin) aufnimmt. Wenn das schlecht geht, steigt das Risiko für Muskelschmerzen.",
        "How well the liver takes up certain cholesterol medicines (statins, especially simvastatin). If uptake is poor, the risk of muscle pain rises.",
        DOC_DE,
        DOC_EN,
        [
            ("Du hast die Variante nicht. Statine werden wie üblich aufgenommen.", "You do not carry the variant. Statins are taken up as usual."),
            ("Du hast eine Kopie. Bei Simvastatin ist das Risiko für Muskelbeschwerden etwas höher; oft passt eine andere Dosis oder ein anderes Statin.", "You carry one copy. With simvastatin the risk of muscle problems is somewhat higher; a different dose or statin often suits better."),
            ("Du hast zwei Kopien. Bei Simvastatin ist das Risiko für Muskelbeschwerden deutlich höher; Ärzte wählen dann meist ein anderes Statin.", "You carry two copies. With simvastatin the risk of muscle problems is clearly higher; doctors usually choose another statin."),
        ],
    ),
    "clotting-study": (
        "Faktor-V-Leiden ist die häufigste erbliche Neigung zu Blutgerinnseln (Thrombosen), etwa in den Beinvenen.",
        "Factor V Leiden is the most common inherited tendency to blood clots (thrombosis), for example in the leg veins.",
        "Wenn du Träger bist: Sag es vor Operationen, bei der Pille, bei Hormontherapie oder in der Schwangerschaft deiner Ärztin oder deinem Arzt. Viel Bewegung und Trinken auf langen Flügen helfen. Ein Labortest kann das Ergebnis bestätigen.",
        "If you are a carrier: tell your doctor before surgery, when taking the pill or hormone therapy, or during pregnancy. Moving around and drinking on long flights help. A lab test can confirm the result.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Dein Thromboserisiko ist erhöht, die meisten Träger bekommen trotzdem nie eine Thrombose.", "You carry one copy. Your risk of blood clots is raised, but most carriers never get one."),
            ("Du hast zwei Kopien. Dein Thromboserisiko ist deutlich erhöht. Das solltest du ärztlich besprechen.", "You carry two copies. Your risk of blood clots is clearly raised. You should discuss this with a doctor."),
        ],
    ),
    "lactase-evolution": (
        "Eine Spurensuche in die Vergangenheit: Diese Variante breitete sich aus, als Menschen in Europa begannen, Milch zu trinken.",
        "A look into the past: this variant spread when people in Europe began drinking milk.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die europäische Milch-Variante nicht. Das ist weltweit der häufigste Fall.", "You do not carry the European milk variant. Worldwide, this is the most common case."),
            ("Du hast eine Kopie der Variante, die sich mit der Milchwirtschaft in Europa ausbreitete.", "You carry one copy of the variant that spread with dairy farming in Europe."),
            ("Du hast zwei Kopien der Variante, die sich mit der Milchwirtschaft in Europa ausbreitete.", "You carry two copies of the variant that spread with dairy farming in Europe."),
        ],
    ),
    "cyp2c19-clopidogrel": (
        "Clopidogrel ist ein Blutverdünner, der erst in der Leber aktiviert werden muss. Ob das gut klappt, hängt vom Gen CYP2C19 ab.",
        "Clopidogrel is a blood thinner that the liver first has to activate. How well this works depends on the CYP2C19 gene.",
        DOC_DE,
        DOC_EN,
        None,
    ),
    "dpyd-splice-fluoropyrimidines": (
        "Das Enzym DPD baut bestimmte Krebsmedikamente ab (Fluoropyrimidine wie 5-FU oder Capecitabin). Fehlt es, können diese Medikamente gefährlich stark wirken.",
        "The enzyme DPD breaks down certain cancer medicines (fluoropyrimidines such as 5-FU or capecitabine). If it is missing, these medicines can act dangerously strongly.",
        "Nur wichtig, wenn eine Chemotherapie mit 5-FU, Capecitabin oder Tegafur geplant ist. Dann vor Beginn unbedingt dem Behandlungsteam zeigen; in vielen Ländern wird ohnehin vorher getestet.",
        "Only important if chemotherapy with 5-FU, capecitabine or tegafur is planned. Then be sure to show it to the care team before treatment starts; many countries test for this anyway.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Dein Körper baut diese Krebsmedikamente langsamer ab; meist wird eine niedrigere Dosis gewählt.", "You carry one copy. Your body breaks down these cancer medicines more slowly; a lower dose is usually chosen."),
            ("Du hast zwei Kopien. Dein Körper kann diese Krebsmedikamente kaum abbauen. Sie dürfen dann meist nicht gegeben werden.", "You carry two copies. Your body can hardly break down these cancer medicines, which usually must not be given."),
        ],
    ),
    "dpyd-ile560ser-fluoropyrimidines": (
        "Eine weitere Variante im Enzym DPD, das bestimmte Krebsmedikamente (Fluoropyrimidine) abbaut.",
        "Another variant in the enzyme DPD, which breaks down certain cancer medicines (fluoropyrimidines).",
        "Nur wichtig, wenn eine Chemotherapie mit 5-FU, Capecitabin oder Tegafur geplant ist. Dann vor Beginn unbedingt dem Behandlungsteam zeigen.",
        "Only important if chemotherapy with 5-FU, capecitabine or tegafur is planned. Then be sure to show it to the care team before treatment starts.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Dein Körper baut diese Krebsmedikamente langsamer ab; meist wird eine niedrigere Dosis gewählt.", "You carry one copy. Your body breaks down these cancer medicines more slowly; a lower dose is usually chosen."),
            ("Du hast zwei Kopien. Dein Körper kann diese Krebsmedikamente kaum abbauen. Sie dürfen dann meist nicht gegeben werden.", "You carry two copies. Your body can hardly break down these cancer medicines, which usually must not be given."),
        ],
    ),
    "cyp3a5-tacrolimus": (
        "Wie schnell der Körper Tacrolimus abbaut, ein Medikament, das nach Organtransplantationen das Immunsystem bremst.",
        "How quickly the body breaks down tacrolimus, a medicine that calms the immune system after organ transplants.",
        "Nur wichtig, wenn du Tacrolimus bekommst. Dann dem Transplantationsteam zeigen; die Dosis wird dort ohnehin über Blutspiegel eingestellt.",
        "Only important if you receive tacrolimus. Then show it to your transplant team; they adjust the dose using blood levels anyway.",
        [
            ("Du bildest das Enzym CYP3A5. Tacrolimus wird schneller abgebaut; oft ist eine höhere Anfangsdosis nötig.", "You make the enzyme CYP3A5. Tacrolimus is broken down faster; a higher starting dose is often needed."),
            ("Du bildest das Enzym CYP3A5 teilweise. Tacrolimus wird schneller abgebaut als bei den meisten Europäern.", "You partly make the enzyme CYP3A5. Tacrolimus is broken down faster than in most Europeans."),
            ("Du bildest kein CYP3A5. Das ist in Europa der häufigste Fall; Tacrolimus wird in der üblichen Dosis gegeben.", "You do not make CYP3A5. This is the most common case in Europe; tacrolimus is given at the usual dose."),
        ],
    ),
    "mc1r-red-hair": (
        "Das Gen MC1R entscheidet mit, ob Haare rot werden und wie hell und sonnenempfindlich die Haut ist.",
        "The MC1R gene helps decide whether hair is red and how fair and sun-sensitive the skin is.",
        "Wenn deine Haut schnell rot wird: Sonnenschutz, Schatten und Kleidung sind für dich besonders wichtig. Lass auffällige Muttermale ärztlich anschauen.",
        "If your skin burns easily: sunscreen, shade and clothing are especially important for you. Have unusual moles checked by a doctor.",
        [
            ("Du hast diese Rothaar-Variante nicht.", "You do not carry this red-hair variant."),
            ("Du hast eine Kopie. Das spricht eher für helle Haut und Sommersprossen, rote Haare sind mit einer Kopie selten.", "You carry one copy. This points to fair skin and freckles; red hair is rare with one copy."),
            ("Du hast zwei Kopien. Das passt stark zu roten Haaren und sehr heller Haut.", "You carry two copies. This fits strongly with red hair and very fair skin."),
        ],
    ),
    "tchh-hair-shape": (
        "Ob Kopfhaar eher glatt oder lockig ist. Ein Gen spielt mit, viele andere auch.",
        "Whether scalp hair tends to be straight or curly. One gene plays a part, many others do too.",
        CURIOUS_DE,
        CURIOUS_EN,
        None,
    ),
    "apoe": (
        "APOE ist ein Fett-Transporteiweiß. Seine Typen ε2, ε3 und ε4 hängen mit dem Risiko für Alzheimer im Alter und mit Blutfetten zusammen.",
        "APOE is a protein that carries fats. Its types ε2, ε3 and ε4 are linked to the risk of Alzheimer's disease in old age and to blood fats.",
        "Überleg dir gut, ob du dieses Ergebnis wissen möchtest. Gesund essen, Bewegung, guter Schlaf, Blutdruck im Blick behalten und geistig aktiv bleiben schützen das Gehirn für alle. Bei Sorgen hilft eine genetische Beratung; ein Labortest kann das Ergebnis bestätigen.",
        "Think carefully about whether you want to know this result. Healthy food, exercise, good sleep, watching your blood pressure and staying mentally active protect the brain for everyone. If you are worried, genetic counselling helps; a lab test can confirm the result.",
        None,
    ),
    "cyp2c9": (
        "Das Enzym CYP2C9 baut unter anderem den Blutverdünner Warfarin, das Epilepsiemittel Phenytoin und einige Schmerzmittel ab.",
        "The enzyme CYP2C9 breaks down, among others, the blood thinner warfarin, the epilepsy medicine phenytoin and some painkillers.",
        DOC_DE,
        DOC_EN,
        None,
    ),
    "cyp2c19": (
        "Das Enzym CYP2C19 aktiviert den Blutverdünner Clopidogrel und baut Magenschutz-Mittel (Protonenpumpenhemmer) und einige Antidepressiva ab.",
        "The enzyme CYP2C19 activates the blood thinner clopidogrel and breaks down stomach-acid medicines (proton pump inhibitors) and some antidepressants.",
        DOC_DE,
        DOC_EN,
        None,
    ),
    "tpmt": (
        "Das Enzym TPMT baut Thiopurine ab, Medikamente gegen Leukämie und chronische Entzündungen (zum Beispiel Azathioprin).",
        "The enzyme TPMT breaks down thiopurines, medicines for leukaemia and chronic inflammation (for example azathioprine).",
        DOC_DE,
        DOC_EN,
        None,
    ),
    "nudt15": (
        "Das Enzym NUDT15 entscheidet mit, wie gut Thiopurine (zum Beispiel Azathioprin) vertragen werden.",
        "The enzyme NUDT15 helps decide how well thiopurines (for example azathioprine) are tolerated.",
        DOC_DE,
        DOC_EN,
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Thiopurine werden schlechter vertragen; meist wird mit einer niedrigeren Dosis begonnen.", "You carry one copy. Thiopurines are tolerated less well; treatment usually starts at a lower dose."),
            ("Du hast zwei Kopien. Thiopurine werden sehr schlecht vertragen. Das muss vor einer Behandlung im Labor bestätigt werden.", "You carry two copies. Thiopurines are tolerated very poorly. This must be confirmed in a lab before treatment."),
        ],
    ),
    "vkorc1": (
        "VKORC1 ist der Angriffspunkt des Blutverdünners Warfarin. Diese Variante bestimmt mit, wie viel Warfarin jemand braucht.",
        "VKORC1 is what the blood thinner warfarin acts on. This variant helps decide how much warfarin someone needs.",
        DOC_DE,
        DOC_EN,
        [
            ("Du hast die Variante nicht. Daraus allein lässt sich deine Warfarin-Dosis nicht ableiten.", "You do not carry the variant. Your warfarin dose cannot be worked out from this alone."),
            ("Du hast eine Kopie. Warfarin wirkt bei dir meist schon in niedrigerer Dosis.", "You carry one copy. Warfarin usually works for you at a lower dose."),
            ("Du hast zwei Kopien. Du reagierst deutlich empfindlicher auf Warfarin und brauchst meist eine viel niedrigere Dosis.", "You carry two copies. You are clearly more sensitive to warfarin and usually need a much lower dose."),
        ],
    ),
    "prothrombin": (
        "Eine erbliche Variante im Gerinnungsfaktor Prothrombin, die die Neigung zu Blutgerinnseln (Thrombosen) erhöht.",
        "An inherited variant in the clotting factor prothrombin that raises the tendency to blood clots (thrombosis).",
        "Wenn du Träger bist: Sag es vor Operationen, bei der Pille, bei Hormontherapie oder in der Schwangerschaft deiner Ärztin oder deinem Arzt. Ein Labortest kann das Ergebnis bestätigen.",
        "If you are a carrier: tell your doctor before surgery, when taking the pill or hormone therapy, or during pregnancy. A lab test can confirm the result.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Dein Thromboserisiko ist erhöht, die meisten Träger bekommen trotzdem nie eine Thrombose.", "You carry one copy. Your risk of blood clots is raised, but most carriers never get one."),
            ("Du hast zwei Kopien. Das ist sehr selten und mit deutlich erhöhtem Thromboserisiko verbunden. Das solltest du ärztlich besprechen.", "You carry two copies. This is very rare and clearly raises the risk of blood clots. You should discuss this with a doctor."),
        ],
    ),
    "adh1b": (
        "Wie schnell dein Körper Alkohol in sein giftiges Abbauprodukt umwandelt. Bei schneller Umwandlung fühlt sich Alkohol oft unangenehm an.",
        "How quickly your body turns alcohol into its toxic breakdown product. With fast conversion, alcohol often feels unpleasant.",
        "Hör auf deinen Körper: Wenn Alkohol dir schnell Unwohlsein bereitet, trink wenig oder gar nicht.",
        "Listen to your body: if alcohol quickly makes you feel unwell, drink little or none.",
        [
            ("Du hast die Variante nicht. Dein Alkoholabbau läuft über diesen Weg wie bei den meisten Europäern.", "You do not carry the variant. Your alcohol breakdown along this route is like that of most Europeans."),
            ("Du hast eine Kopie. Alkohol wird schneller umgewandelt; viele Träger trinken deshalb weniger.", "You carry one copy. Alcohol is converted faster; many carriers drink less because of this."),
            ("Du hast zwei Kopien. Alkohol wird deutlich schneller umgewandelt und fühlt sich oft unangenehm an.", "You carry two copies. Alcohol is converted much faster and often feels unpleasant."),
        ],
    ),
    "slc24a5-skin": (
        "Eine Variante, die einen großen Teil der Unterschiede in der Hautfarbe zwischen Weltregionen erklärt.",
        "A variant that explains a large part of the differences in skin colour between world regions.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Variante für hellere Haut nicht.", "You do not carry the variant for lighter skin."),
            ("Du hast eine Kopie der Variante für hellere Haut.", "You carry one copy of the variant for lighter skin."),
            ("Du hast zwei Kopien der Variante für hellere Haut, wie die meisten Menschen in Europa.", "You carry two copies of the variant for lighter skin, like most people in Europe."),
        ],
    ),
    "fut2-secretor": (
        "Ob du Blutgruppen-Stoffe in Speichel und Darm abgibst (Sekretor). Das beeinflusst zum Beispiel, wie leicht dich bestimmte Magen-Darm-Viren (Noroviren) anstecken.",
        "Whether you release blood-group substances into saliva and the gut (secretor). This affects, for example, how easily certain stomach viruses (noroviruses) infect you.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du bist wahrscheinlich Sekretor, wie die meisten Menschen.", "You are probably a secretor, like most people."),
            ("Du bist wahrscheinlich Sekretor. Eine funktionierende Kopie reicht dafür.", "You are probably a secretor. One working copy is enough."),
            ("Du bist wahrscheinlich Nicht-Sekretor. In Studien stecken sich solche Menschen seltener mit häufigen Noroviren an und haben etwas höheres Vitamin B12.", "You are probably a non-secretor. In studies such people catch common noroviruses less often and have slightly higher vitamin B12."),
        ],
    ),
    "gc-vitamin-d": (
        "Das Eiweiß, das Vitamin D im Blut transportiert. Diese Variante beeinflusst, wie hoch der gemessene Vitamin-D-Wert ist.",
        "The protein that carries vitamin D in the blood. This variant affects how high the measured vitamin D level is.",
        "Sonne, Ernährung und Jahreszeit wiegen viel mehr als diese Variante. Wenn du wissen willst, wie dein Vitamin-D-Spiegel ist, lass ihn messen, statt nach dem Test zu dosieren.",
        "Sunlight, diet and season matter far more than this variant. If you want to know your vitamin D level, have it measured instead of dosing by the test.",
        [
            ("Du hast die Variante nicht, die mit etwas niedrigerem Vitamin D verbunden ist.", "You do not carry the variant linked to slightly lower vitamin D."),
            ("Du hast eine Kopie. Im Mittel ist der Vitamin-D-Wert damit ein wenig niedriger.", "You carry one copy. On average, vitamin D levels are a little lower with it."),
            ("Du hast zwei Kopien. Im Mittel ist der Vitamin-D-Wert damit etwas niedriger.", "You carry two copies. On average, vitamin D levels are somewhat lower with it."),
        ],
    ),
    "edar-hair": (
        "Eine Variante, die in Ostasien häufig ist und mit dickeren Kopfhaaren zusammenhängt.",
        "A variant that is common in East Asia and linked to thicker scalp hair.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Sie hängt mit etwas dickeren Haaren zusammen.", "You carry one copy. It is linked to somewhat thicker hair."),
            ("Du hast zwei Kopien. Sie hängen mit dickeren, glatteren Haaren zusammen.", "You carry two copies. They are linked to thicker, straighter hair."),
        ],
    ),
    "mthfr-c677t": (
        "Ein Enzym im Folsäure-Stoffwechsel. Diese Variante ist sehr häufig und wird im Internet oft überschätzt.",
        "An enzyme in folate metabolism. This variant is very common and is often overrated on the internet.",
        "Keine Behandlung und keine speziellen Nahrungsergänzungen nötig. Fachgesellschaften raten von Tests und Therapien allein wegen dieser Variante ab. Folsäure aus Gemüse und, bei Kinderwunsch, die übliche Folsäure-Empfehlung genügen.",
        "No treatment and no special supplements needed. Medical societies advise against testing and treatment for this variant alone. Folate from vegetables and, when planning a pregnancy, the usual folic acid advice are enough.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Das ist sehr häufig und für die Gesundheit ohne bekannte Bedeutung.", "You carry one copy. This is very common and has no known health meaning."),
            ("Du hast zwei Kopien. Das Enzym arbeitet etwas langsamer. Für sich allein ist das keine Krankheit und kein Grund für eine Behandlung.", "You carry two copies. The enzyme works a little more slowly. On its own this is not a disease and no reason for treatment."),
        ],
    ),
    "mc1r-r160w": (
        "Eine weitere Variante in MC1R, dem Gen für rote Haare, helle Haut und Sommersprossen.",
        "Another variant in MC1R, the gene for red hair, fair skin and freckles.",
        "Wenn deine Haut schnell rot wird: Sonnenschutz, Schatten und Kleidung sind für dich besonders wichtig.",
        "If your skin burns easily: sunscreen, shade and clothing are especially important for you.",
        [
            ("Du hast diese Variante nicht.", "You do not carry this variant."),
            ("Du hast eine Kopie. Das spricht eher für helle Haut und Sommersprossen.", "You carry one copy. This points to fair skin and freckles."),
            ("Du hast zwei Kopien. Das passt stark zu roten Haaren und sehr heller Haut.", "You carry two copies. This fits strongly with red hair and very fair skin."),
        ],
    ),
    "oca2-r419q": (
        "Eine Variante im Gen OCA2, die mit grünen oder haselnussbraunen Augen zusammenhängt.",
        "A variant in the OCA2 gene linked to green or hazel eyes.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Sie spricht eher für grüne oder haselnussbraune als für braune Augen.", "You carry one copy. It points to green or hazel rather than brown eyes."),
            ("Du hast zwei Kopien. Sie passen zu grünen oder haselnussbraunen Augen.", "You carry two copies. They fit with green or hazel eyes."),
        ],
    ),
    "irf4-freckles": (
        "Ob jemand leicht Sommersprossen bekommt und wie sonnenempfindlich die Haut ist.",
        "Whether someone gets freckles easily and how sun-sensitive the skin is.",
        "Wenn deine Haut schnell rot wird: Sonnenschutz und Schatten sind für dich besonders wichtig.",
        "If your skin burns easily: sunscreen and shade are especially important for you.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Sie hängt mit Sommersprossen und sonnenempfindlicherer Haut zusammen.", "You carry one copy. It is linked to freckles and more sun-sensitive skin."),
            ("Du hast zwei Kopien. Sie hängen deutlich mit Sommersprossen und sonnenempfindlicher Haut zusammen.", "You carry two copies. They are clearly linked to freckles and sun-sensitive skin."),
        ],
    ),
    "tyr-light-eyes": (
        "Eine Variante im wichtigsten Enzym für die Pigmentbildung. Sie hängt mit helleren Augen und empfindlicherer Haut zusammen.",
        "A variant in the main enzyme for making pigment. It is linked to lighter eyes and more sensitive skin.",
        "Wenn deine Haut schnell rot wird: Sonnenschutz und Schatten sind für dich besonders wichtig.",
        "If your skin burns easily: sunscreen and shade are especially important for you.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Sie hängt mit helleren Augen und sonnenempfindlicherer Haut zusammen.", "You carry one copy. It is linked to lighter eyes and more sun-sensitive skin."),
            ("Du hast zwei Kopien. Sie hängen mit blauen Augen und sonnenempfindlicher Haut zusammen.", "You carry two copies. They are linked to blue eyes and sun-sensitive skin."),
        ],
    ),
    "tyr-s192y": (
        "Eine Variante im wichtigsten Enzym für die Pigmentbildung, die mit hellerer Haut zusammenhängt.",
        "A variant in the main enzyme for making pigment, linked to lighter skin.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Sie hängt mit etwas hellerer Haut zusammen.", "You carry one copy. It is linked to slightly lighter skin."),
            ("Du hast zwei Kopien. Sie hängen mit hellerer Haut zusammen.", "You carry two copies. They are linked to lighter skin."),
        ],
    ),
    "kitlg-blond": (
        "Eine Variante, die bei Menschen aus Nordeuropa mit blondem Haar zusammenhängt.",
        "A variant linked to blond hair in people from Northern Europe.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Blond-Variante nicht.", "You do not carry the blond variant."),
            ("Du hast eine Kopie. Sie hängt mit hellerem Haar zusammen.", "You carry one copy. It is linked to lighter hair."),
            ("Du hast zwei Kopien. Sie hängen deutlich mit blondem Haar zusammen.", "You carry two copies. They are clearly linked to blond hair."),
        ],
    ),
    "hmga2-height": (
        "Eine von Tausenden Erbanlagen für die Körpergröße. Jede einzelne macht nur einen winzigen Unterschied.",
        "One of thousands of inherited variants for height. Each one makes only a tiny difference.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Das macht im Mittel etwa einen halben Zentimeter aus, kaum mehr als eine Schuhsohle.", "You carry one copy. On average that is about half a centimetre, hardly more than a shoe sole."),
            ("Du hast zwei Kopien. Das macht im Mittel knapp einen Zentimeter aus.", "You carry two copies. On average that is just under a centimetre."),
        ],
    ),
    "or7d4-androstenone": (
        "Wie du einen Duftstoff aus Schweiß und Eberfleisch wahrnimmst: als unangenehm, als süßlich oder fast gar nicht.",
        "How you perceive a scent from sweat and boar meat: as unpleasant, as sweet, or hardly at all.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Variante nicht. Menschen mit diesem Typ finden den Duft oft stark und unangenehm.", "You do not carry the variant. People with this type often find the scent strong and unpleasant."),
            ("Du hast eine Kopie. Der Duft wirkt wahrscheinlich schwächer und weniger unangenehm.", "You carry one copy. The scent probably seems weaker and less unpleasant."),
            ("Du hast zwei Kopien. Du riechst den Duft wahrscheinlich nur schwach.", "You carry two copies. You probably smell the scent only faintly."),
        ],
    ),
    "asparagus-smell": (
        "Ob du den typischen Geruch im Urin nach dem Spargelessen riechst. Nicht alle Menschen können das.",
        "Whether you can smell the typical odour in urine after eating asparagus. Not everyone can.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Variante nicht. Du riechst den Spargelgeruch wahrscheinlich eher.", "You do not carry the variant. You are more likely to smell the asparagus odour."),
            ("Du hast eine Kopie. Deine Chance, den Geruch zu riechen, liegt im Durchschnitt.", "You carry one copy. Your chance of smelling the odour is average."),
            ("Du hast zwei Kopien. Du riechst den Spargelgeruch etwas seltener.", "You carry two copies. You are a bit less likely to smell the asparagus odour."),
        ],
    ),
    "adora2a-caffeine-anxiety": (
        "Ob Kaffee bei dir eher Nervosität und Unruhe auslöst.",
        "Whether coffee tends to make you nervous and jittery.",
        "Achte darauf, wie Kaffee bei dir wirkt. Wenn er dich unruhig macht, probier weniger oder entkoffeinierten Kaffee.",
        "Notice how coffee affects you. If it makes you jittery, try less or decaf.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. In Studien macht Kaffee Menschen mit diesem Typ nicht deutlich unruhiger.", "You carry one copy. In studies, coffee did not make people with this type clearly more jittery."),
            ("Du hast zwei Kopien. In Studien macht Kaffee Menschen mit diesem Typ eher ängstlich oder unruhig.", "You carry two copies. In studies, coffee tended to make people with this type anxious or jittery."),
        ],
    ),
    "ahr-coffee-intake": (
        "Eine Variante, die beeinflusst, wie viel Kaffee Menschen im Schnitt trinken, vermutlich weil sie Koffein schneller abbauen.",
        "A variant that affects how much coffee people drink on average, probably because they break down caffeine faster.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Menschen mit diesem Typ trinken im Schnitt etwas mehr Kaffee.", "You carry one copy. People with this type drink a little more coffee on average."),
            ("Du hast zwei Kopien. Menschen mit diesem Typ trinken im Schnitt mehr Kaffee.", "You carry two copies. People with this type drink more coffee on average."),
        ],
    ),
    "bco1-beta-carotene": (
        "Wie gut dein Körper Beta-Carotin aus Karotten und anderem Gemüse in Vitamin A umwandelt.",
        "How well your body turns beta-carotene from carrots and other vegetables into vitamin A.",
        "Bei abwechslungsreicher Ernährung ist nichts zu tun. Wer sich vegan ernährt, kann zusätzlich auf Vitamin-A-reiche Lebensmittel achten. Nimm hoch dosiertes Vitamin A nicht ohne ärztlichen Rat.",
        "With a varied diet there is nothing to do. If you eat vegan, you can also pay attention to foods rich in vitamin A. Do not take high-dose vitamin A without medical advice.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Die Umwandlung in Vitamin A ist etwas geringer.", "You carry one copy. Conversion into vitamin A is a little lower."),
            ("Du hast zwei Kopien. Die Umwandlung in Vitamin A ist geringer.", "You carry two copies. Conversion into vitamin A is lower."),
        ],
    ),
    "fads1-omega": (
        "Wie gut dein Körper pflanzliche Omega-Fettsäuren (etwa aus Leinöl) in die langen Formen umbaut, die sonst vor allem in Fisch stecken.",
        "How well your body turns plant omega fatty acids (for example from linseed oil) into the long forms otherwise found mainly in fish.",
        "Nichts Besonderes zu tun. Wer keinen Fisch isst, kann auf Algenöl oder andere direkte Quellen langkettiger Omega-3-Fettsäuren achten.",
        "Nothing special to do. If you do not eat fish, you can look to algae oil or other direct sources of long-chain omega-3 fatty acids.",
        [
            ("Du hast die Variante nicht. Dein Körper baut pflanzliche Fettsäuren eher gut um.", "You do not carry the variant. Your body tends to convert plant fatty acids well."),
            ("Du hast eine Kopie. Der Umbau pflanzlicher Fettsäuren ist etwas geringer.", "You carry one copy. Conversion of plant fatty acids is a little lower."),
            ("Du hast zwei Kopien. Der Umbau pflanzlicher Fettsäuren ist geringer.", "You carry two copies. Conversion of plant fatty acids is lower."),
        ],
    ),
    "fto-weight": (
        "Die bekannteste Erbanlage für das Körpergewicht. Ihr Effekt ist im Mittel klein.",
        "The best-known inherited variant for body weight. On average its effect is small.",
        "Bewegung schwächt den Effekt dieser Variante in Studien deutlich ab. Für dein Gewicht zählen Essen, Bewegung und Schlaf viel mehr als dieses Ergebnis.",
        "In studies, exercise clearly weakens the effect of this variant. For your weight, food, exercise and sleep matter far more than this result.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Im Mittel bedeutet das etwas mehr Körpergewicht, etwa ein Kilogramm.", "You carry one copy. On average this means slightly more body weight, about one kilogram."),
            ("Du hast zwei Kopien. Im Mittel bedeutet das einige Kilogramm mehr. Viele Träger haben trotzdem ein normales Gewicht.", "You carry two copies. On average this means a few kilograms more. Many carriers still have a normal weight."),
        ],
    ),
    "mc4r-weight": (
        "Ein Rezeptor im Gehirn, der meldet, wann du satt bist. Diese häufige Variante hat einen kleinen Effekt auf den Appetit.",
        "A receptor in the brain that signals when you are full. This common variant has a small effect on appetite.",
        "Nichts Besonderes zu tun. Regelmäßige Mahlzeiten mit Gemüse, Eiweiß und Ballaststoffen helfen, satt zu werden.",
        "Nothing special to do. Regular meals with vegetables, protein and fibre help you feel full.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Im Mittel ist der BMI damit ein wenig höher.", "You carry one copy. On average the BMI is a little higher with it."),
            ("Du hast zwei Kopien. Im Mittel sind BMI und Fettmasse damit etwas höher.", "You carry two copies. On average BMI and fat mass are somewhat higher with it."),
        ],
    ),
    "comt-val158met": (
        "Ein Enzym, das Botenstoffe wie Dopamin abbaut. Die Variante wird mit Schmerzempfinden und Stressverarbeitung in Verbindung gebracht.",
        "An enzyme that breaks down messengers such as dopamine. The variant has been linked to pain sensitivity and how people handle stress.",
        CURIOUS_DE,
        CURIOUS_EN,
        [
            ("Du hast zwei Kopien der aktiveren Form des Enzyms.", "You carry two copies of the more active form of the enzyme."),
            ("Du hast je eine Kopie beider Formen. Das ist der häufigste Typ.", "You carry one copy of each form. This is the most common type."),
            ("Du hast zwei Kopien der weniger aktiven Form. In einer Studie reagierten solche Menschen etwas stärker auf Schmerz.", "You carry two copies of the less active form. In one study such people reacted a little more strongly to pain."),
        ],
    ),
    "foxo3-longevity": (
        "Ein Gen für Zellschutz, dessen Variante bei sehr alten Menschen etwas häufiger gefunden wurde.",
        "A gene for cell protection whose variant was found a little more often in very old people.",
        "Nichts zu tun. Wie alt du wirst, hängt vor allem von Lebensstil, Umwelt und Zufall ab.",
        "Nothing to do. How long you live depends mostly on lifestyle, environment and chance.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie der Variante, die bei sehr alten Menschen etwas häufiger ist.", "You carry one copy of the variant that is a little more common in very old people."),
            ("Du hast zwei Kopien der Variante, die bei sehr alten Menschen häufiger ist.", "You carry two copies of the variant that is more common in very old people."),
        ],
    ),
    "chrna5-nicotine": (
        "Ein Nikotin-Rezeptor im Gehirn. Bei Rauchenden hängt diese Variante damit zusammen, wie stark sie abhängig werden.",
        "A nicotine receptor in the brain. In smokers, this variant is linked to how strongly they become dependent.",
        "Wenn du rauchst: Aufhören lohnt sich immer, unabhängig vom Ergebnis. Hilfe beim Aufhören (Beratung, Nikotinersatz) verdoppelt die Chancen. Wenn du nicht rauchst, ist nichts zu tun.",
        "If you smoke: quitting is always worth it, whatever the result. Help with quitting (counselling, nicotine replacement) doubles the chances. If you do not smoke, there is nothing to do.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Rauchende mit diesem Typ rauchen im Schnitt etwas mehr.", "You carry one copy. Smokers with this type smoke a little more on average."),
            ("Du hast zwei Kopien. Rauchende mit diesem Typ werden im Schnitt stärker abhängig.", "You carry two copies. Smokers with this type tend to become more strongly dependent."),
        ],
    ),
    "cad-9p21": (
        "Die bekannteste Erbanlage für Herzinfarkt und verengte Herzkranzgefäße. Sie ist sehr häufig und hat einen kleinen Effekt.",
        "The best-known inherited variant for heart attack and narrowed heart arteries. It is very common and has a small effect.",
        "Für dein Herz zählen Blutdruck, Cholesterin, Rauchen, Bewegung, Gewicht und Blutzucker viel mehr. Lass diese Werte regelmäßig beim Gesundheits-Check messen.",
        "For your heart, blood pressure, cholesterol, smoking, exercise, weight and blood sugar matter far more. Have these checked regularly at a health check-up.",
        [
            ("Du hast die Risikovariante nicht. Dein Herzrisiko hängt trotzdem vor allem vom Lebensstil ab.", "You do not carry the risk variant. Your heart risk still depends mainly on lifestyle."),
            ("Du hast eine Kopie. Das ist sehr häufig und erhöht das Risiko im Mittel leicht.", "You carry one copy. This is very common and raises the risk slightly on average."),
            ("Du hast zwei Kopien. Das Risiko für Herzkrankheiten ist im Mittel moderat erhöht. Umso mehr lohnt es sich, auf Blutdruck und Cholesterin zu achten.", "You carry two copies. On average the risk of heart disease is moderately raised. All the more reason to keep an eye on blood pressure and cholesterol."),
        ],
    ),
    "pitx2-atrial-fibrillation": (
        "Die stärkste häufige Erbanlage für Vorhofflimmern, eine Herzrhythmusstörung, die vor allem im Alter auftritt.",
        "The strongest common inherited variant for atrial fibrillation, a heart rhythm problem that mostly occurs in older age.",
        "Achte auf Herzstolpern, Herzrasen oder unregelmäßigen Puls und lass das dann ärztlich abklären. Blutdruck, Gewicht und wenig Alkohol senken das Risiko für alle.",
        "Watch for palpitations, a racing heart or an irregular pulse, and have it checked by a doctor if it happens. Blood pressure, weight and little alcohol lower the risk for everyone.",
        [
            ("Du hast die Risikovariante nicht.", "You do not carry the risk variant."),
            ("Du hast eine Kopie. Das Risiko für Vorhofflimmern ist im Mittel höher, die meisten Träger bekommen es trotzdem nicht.", "You carry one copy. On average the risk of atrial fibrillation is higher, but most carriers never get it."),
            ("Du hast zwei Kopien. Das Risiko für Vorhofflimmern ist im Mittel deutlich höher.", "You carry two copies. On average the risk of atrial fibrillation is clearly higher."),
        ],
    ),
    "lpa-lipoprotein-a": (
        "Lipoprotein(a) ist ein Blutfett, das fast nur von den Genen abhängt. Hohe Werte erhöhen das Risiko für Herzinfarkt.",
        "Lipoprotein(a) is a blood fat that depends almost only on your genes. High levels raise the risk of heart attack.",
        "Lp(a) lässt sich einmal im Leben mit einer einfachen Blutabnahme messen. Das sagt viel mehr als dieser Test. Frag beim nächsten Gesundheits-Check danach, besonders wenn es in deiner Familie früh Herzinfarkte gab.",
        "Lp(a) can be measured once in a lifetime with a simple blood test, which says much more than this test. Ask for it at your next health check-up, especially if heart attacks happened early in your family.",
        [
            ("Du hast die Variante nicht. Dein Lp(a) kann trotzdem aus anderen Gründen hoch sein.", "You do not carry the variant. Your Lp(a) can still be high for other reasons."),
            ("Du hast eine Kopie. Dein Lp(a)-Wert ist damit wahrscheinlich höher. Eine Messung lohnt sich.", "You carry one copy. Your Lp(a) is probably higher with it. A measurement is worthwhile."),
            ("Du hast zwei Kopien. Dein Lp(a)-Wert ist damit wahrscheinlich deutlich höher. Eine Messung lohnt sich.", "You carry two copies. Your Lp(a) is probably clearly higher with it. A measurement is worthwhile."),
        ],
    ),
    "pcsk9-r46l": (
        "Eine seltene, eher schützende Variante, die das schlechte Cholesterin (LDL) senkt.",
        "A rare, rather protective variant that lowers the bad cholesterol (LDL).",
        "Nichts Besonderes zu tun. Dein Cholesterin lässt sich beim Gesundheits-Check messen.",
        "Nothing special to do. Your cholesterol can be measured at a health check-up.",
        [
            ("Du hast die Variante nicht. Das ist der häufige Typ.", "You do not carry the variant. This is the common type."),
            ("Du hast eine Kopie. Sie senkt im Mittel das LDL-Cholesterin und das Herzrisiko etwas.", "You carry one copy. On average it lowers LDL cholesterol and heart risk a little."),
            ("Du hast zwei Kopien. Das ist sehr selten und geht mit niedrigem LDL-Cholesterin einher.", "You carry two copies. This is very rare and goes with low LDL cholesterol."),
        ],
    ),
    "ackr1-duffy-null": (
        "Eine Blutgruppe auf den roten Blutkörperchen. Fehlt sie, sind im Blutbild oft weniger weiße Blutkörperchen (Neutrophile) zu sehen, ganz ohne Krankheit.",
        "A blood group on red blood cells. When it is missing, blood tests often show fewer white blood cells (neutrophils), without any disease.",
        "Bei zwei Kopien: Wenn dein Blutbild einmal niedrige Neutrophile zeigt, erwähne diesen harmlosen Typ. Er kann unnötige Abklärungen ersparen. Sonst ist nichts zu tun.",
        "With two copies: if a blood test ever shows low neutrophils, mention this harmless type. It can save unnecessary tests. Otherwise there is nothing to do.",
        [
            ("Du bildest die Duffy-Blutgruppe.", "You make the Duffy blood group."),
            ("Du bildest die Duffy-Blutgruppe weiterhin.", "You still make the Duffy blood group."),
            ("Du bildest die Duffy-Blutgruppe nicht. Dein Blutbild zeigt deshalb wahrscheinlich natürlich weniger Neutrophile; das ist harmlos.", "You do not make the Duffy blood group. Your blood tests therefore probably show naturally fewer neutrophils; this is harmless."),
        ],
    ),
    "serpina1-pi-z": (
        "Alpha-1-Antitrypsin schützt die Lunge. Die Z-Variante kann zu einem Mangel führen, der Lunge und Leber schadet.",
        "Alpha-1 antitrypsin protects the lungs. The Z variant can cause a deficiency that harms the lungs and liver.",
        "Nicht rauchen ist für Träger das Wichtigste. Bei zwei Kopien: Lass den Alpha-1-Antitrypsin-Wert im Blut messen und sprich mit deiner Ärztin oder deinem Arzt.",
        "Not smoking is the most important thing for carriers. With two copies: have your alpha-1 antitrypsin level measured and talk to your doctor.",
        [
            ("Du hast die Z-Variante nicht.", "You do not carry the Z variant."),
            ("Du hast eine Kopie. Du bist Trägerin oder Träger mit leicht weniger Schutz für die Lunge. Rauchen schadet dir besonders.", "You carry one copy. You are a carrier with slightly less lung protection. Smoking harms you especially."),
            ("Du hast zwei Kopien. Das passt zu einem schweren Mangel. Das sollte im Labor bestätigt und ärztlich besprochen werden.", "You carry two copies. This fits a severe deficiency. It should be confirmed in a lab and discussed with a doctor."),
        ],
    ),
    "cfh-y402h": (
        "Eine der zwei stärksten Erbanlagen für die altersbedingte Makuladegeneration, eine Augenkrankheit, die im Alter das scharfe Sehen schwächt.",
        "One of the two strongest inherited variants for age-related macular degeneration, an eye disease that weakens sharp vision in old age.",
        "Nicht rauchen, Gemüse und Obst schützen die Augen. Ab etwa 50 sind regelmäßige Kontrollen beim Augenarzt sinnvoll, besonders wenn Verwandte betroffen sind.",
        "Not smoking, vegetables and fruit protect the eyes. From about age 50, regular eye check-ups are sensible, especially if relatives are affected.",
        [
            ("Du hast die Risikovariante nicht.", "You do not carry the risk variant."),
            ("Du hast eine Kopie. Das Risiko für die Augenkrankheit im Alter ist im Mittel höher.", "You carry one copy. On average the risk of this eye disease in old age is higher."),
            ("Du hast zwei Kopien. Das Risiko für die Augenkrankheit im Alter ist im Mittel deutlich höher.", "You carry two copies. On average the risk of this eye disease in old age is clearly higher."),
        ],
    ),
    "arms2-a69s": (
        "Die zweite starke Erbanlage für die altersbedingte Makuladegeneration, eine Augenkrankheit im Alter.",
        "The second strong inherited variant for age-related macular degeneration, an eye disease of old age.",
        "Nicht rauchen, Gemüse und Obst schützen die Augen. Ab etwa 50 sind regelmäßige Kontrollen beim Augenarzt sinnvoll.",
        "Not smoking, vegetables and fruit protect the eyes. From about age 50, regular eye check-ups are sensible.",
        [
            ("Du hast die Risikovariante nicht.", "You do not carry the risk variant."),
            ("Du hast eine Kopie. Das Risiko für die Augenkrankheit im Alter ist im Mittel höher.", "You carry one copy. On average the risk of this eye disease in old age is higher."),
            ("Du hast zwei Kopien. Das Risiko für die Augenkrankheit im Alter ist im Mittel deutlich höher.", "You carry two copies. On average the risk of this eye disease in old age is clearly higher."),
        ],
    ),
    "hla-dq2-celiac": (
        "Zöliakie ist eine Unverträglichkeit von Gluten (Klebereiweiß in Weizen, Roggen, Gerste). Fast alle Betroffenen tragen HLA-DQ2 oder HLA-DQ8.",
        "Coeliac disease is an intolerance to gluten (a protein in wheat, rye and barley). Almost everyone with it carries HLA-DQ2 or HLA-DQ8.",
        "Iss nicht auf Verdacht glutenfrei. Wenn du Bauchbeschwerden, Durchfall oder Eisenmangel hast, lass einen Bluttest auf Zöliakie machen, solange du noch Gluten isst. Ohne passende Erbanlage ist Zöliakie sehr unwahrscheinlich.",
        "Do not go gluten-free on suspicion. If you have stomach trouble, diarrhoea or iron deficiency, get a blood test for coeliac disease while you still eat gluten. Without a matching genetic type, coeliac disease is very unlikely.",
        [
            ("An dieser Stelle zeigt sich kein HLA-DQ2.5. Die zweite Form, HLA-DQ8, wird separat geprüft.", "No HLA-DQ2.5 shows at this position. The second form, HLA-DQ8, is checked separately."),
            ("Du trägst wahrscheinlich eine Kopie von HLA-DQ2.5. Das haben viele Menschen; die meisten bekommen nie Zöliakie.", "You probably carry one copy of HLA-DQ2.5. Many people do; most never get coeliac disease."),
            ("Du trägst wahrscheinlich zwei Kopien von HLA-DQ2.5. Das genetische Risiko ist am höchsten, die meisten Träger bekommen trotzdem nie Zöliakie.", "You probably carry two copies of HLA-DQ2.5. The genetic risk is highest, but most carriers still never get coeliac disease."),
        ],
    ),
    "hla-dq8-celiac": (
        "HLA-DQ8 ist die zweite Erbanlage, die Zöliakie (Gluten-Unverträglichkeit) möglich macht.",
        "HLA-DQ8 is the second genetic type that makes coeliac disease (gluten intolerance) possible.",
        "Iss nicht auf Verdacht glutenfrei. Bei Beschwerden lass einen Bluttest auf Zöliakie machen, solange du noch Gluten isst.",
        "Do not go gluten-free on suspicion. If you have symptoms, get a blood test for coeliac disease while you still eat gluten.",
        [
            ("An dieser Stelle zeigt sich kein HLA-DQ8.", "No HLA-DQ8 shows at this position."),
            ("Du trägst wahrscheinlich eine Kopie von HLA-DQ8. Die meisten Träger bekommen nie Zöliakie.", "You probably carry one copy of HLA-DQ8. Most carriers never get coeliac disease."),
            ("Du trägst wahrscheinlich zwei Kopien von HLA-DQ8. Die meisten Träger bekommen trotzdem nie Zöliakie.", "You probably carry two copies of HLA-DQ8. Most carriers still never get coeliac disease."),
        ],
    ),
    "hla-b27": (
        "HLA-B27 ist die stärkste Erbanlage für Morbus Bechterew, eine entzündliche Erkrankung der Wirbelsäule.",
        "HLA-B27 is the strongest genetic factor for ankylosing spondylitis, an inflammatory disease of the spine.",
        "Bei Rückenschmerzen, die nachts oder morgens schlimmer sind und bei Bewegung besser werden, oder bei einem roten, schmerzenden Auge: ärztlich abklären lassen und das Ergebnis erwähnen. Sonst ist nichts zu tun.",
        "If you have back pain that is worse at night or in the morning and gets better with movement, or a red, painful eye: get it checked and mention this result. Otherwise there is nothing to do.",
        [
            ("An dieser Stelle zeigt sich kein HLA-B27.", "No HLA-B27 shows at this position."),
            ("Du trägst wahrscheinlich HLA-B27. Die meisten Träger bleiben gesund, Morbus Bechterew ist bei ihnen aber häufiger.", "You probably carry HLA-B27. Most carriers stay healthy, but ankylosing spondylitis is more common among them."),
            ("Du trägst wahrscheinlich zwei Kopien von HLA-B27. Das ist selten; die meisten Träger bleiben gesund.", "You probably carry two copies of HLA-B27. This is rare; most carriers stay healthy."),
        ],
    ),
    "nod2-r702w": (
        "Eine Variante in einem Gen der Darmabwehr, die das Risiko für Morbus Crohn erhöht, eine chronische Darmentzündung.",
        "A variant in a gene of the gut's defences that raises the risk of Crohn's disease, a chronic bowel inflammation.",
        "Nicht rauchen senkt das Risiko für Morbus Crohn. Bei länger anhaltendem Durchfall, Bauchschmerzen oder Gewichtsverlust ärztlich abklären lassen.",
        "Not smoking lowers the risk of Crohn's disease. If you have lasting diarrhoea, stomach pain or weight loss, get it checked by a doctor.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Das Risiko ist leicht erhöht, die meisten Träger bekommen nie Morbus Crohn.", "You carry one copy. The risk is slightly raised; most carriers never get Crohn's disease."),
            ("Du hast zwei Kopien. Das Risiko für Morbus Crohn ist deutlich erhöht.", "You carry two copies. The risk of Crohn's disease is clearly raised."),
        ],
    ),
    "ugt1a1-gilbert": (
        "Ein Enzym, das den gelben Blutfarbstoff Bilirubin abbaut. Arbeitet es langsamer, entsteht das harmlose Gilbert-Syndrom.",
        "An enzyme that breaks down the yellow blood pigment bilirubin. When it works more slowly, the harmless Gilbert syndrome results.",
        "Meist nichts zu tun. Wenn bei Blutwerten einmal leicht erhöhtes Bilirubin auffällt oder du beim Fasten leicht gelbe Augen bekommst, erwähne das Ergebnis. Vor einer Chemotherapie mit Irinotecan sollte es das Behandlungsteam wissen.",
        "Usually nothing to do. If a blood test ever shows slightly raised bilirubin, or your eyes turn a little yellow when fasting, mention this result. Before chemotherapy with irinotecan, the care team should know.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Dein Bilirubin ist vielleicht etwas höher, das ist harmlos.", "You carry one copy. Your bilirubin may be a little higher; this is harmless."),
            ("Du hast zwei Kopien. Das passt zum harmlosen Gilbert-Syndrom: Bilirubin kann zeitweise steigen, etwa beim Fasten. Einige Medikamente werden langsamer abgebaut.", "You carry two copies. This fits the harmless Gilbert syndrome: bilirubin can rise at times, for example when fasting. Some medicines are broken down more slowly."),
        ],
    ),
    "abcg2-urate": (
        "Ein Transporter, der Harnsäure aus dem Körper schafft. Arbeitet er schlechter, steigt die Harnsäure und damit das Risiko für Gicht.",
        "A transporter that removes uric acid from the body. When it works less well, uric acid rises and with it the risk of gout.",
        "Viel trinken, wenig Alkohol (vor allem Bier), wenig süße Getränke und weniger Fleisch senken die Harnsäure. Lass sie bei einem Gesundheits-Check messen. Wenn du Rosuvastatin bekommst, zeig das Ergebnis deiner Ärztin oder deinem Arzt.",
        "Drinking plenty of water, little alcohol (especially beer), few sugary drinks and less meat lower uric acid. Have it measured at a health check-up. If you take rosuvastatin, show the result to your doctor.",
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Deine Harnsäure ist im Mittel etwas höher und das Gichtrisiko leicht erhöht.", "You carry one copy. On average your uric acid is somewhat higher and the gout risk slightly raised."),
            ("Du hast zwei Kopien. Deine Harnsäure ist im Mittel deutlich höher und das Gichtrisiko erhöht.", "You carry two copies. On average your uric acid is clearly higher and the gout risk raised."),
        ],
    ),
    "cyp4f2-warfarin": (
        "Ein Enzym, das Vitamin K abbaut. Es beeinflusst, wie viel vom Blutverdünner Warfarin jemand braucht.",
        "An enzyme that breaks down vitamin K. It affects how much of the blood thinner warfarin someone needs.",
        DOC_DE,
        DOC_EN,
        [
            ("Du hast die Variante nicht.", "You do not carry the variant."),
            ("Du hast eine Kopie. Du brauchst von Warfarin vielleicht etwas mehr.", "You carry one copy. You may need a little more warfarin."),
            ("Du hast zwei Kopien. Du brauchst von Warfarin wahrscheinlich etwas mehr.", "You carry two copies. You probably need a little more warfarin."),
        ],
    ),
}

# Outcome rules: plain meaning per outcome, in the catalog's order.
OUTCOMES = {
    "lactase": [
        ("Du hast die Variante, mit der die meisten Europäer Milch auch als Erwachsene gut vertragen.", "You carry the variant that lets most Europeans digest milk as adults."),
        ("Die Variante, mit der Erwachsene Milch gut vertragen, fehlt bei dir. Viele Menschen ohne sie bekommen von viel Milch Bauchbeschwerden, aber nicht alle.", "You do not carry the variant that lets adults digest milk well. Many people without it get stomach trouble from a lot of milk, but not all."),
    ],
    "earwax": [
        ("Dein Ohrenschmalz ist wahrscheinlich trocken und krümelig. Das ist in Ostasien häufig.", "Your earwax is probably dry and flaky. This is common in East Asia."),
        ("Dein Ohrenschmalz ist wahrscheinlich feucht und klebrig, wie bei den meisten Europäern.", "Your earwax is probably wet and sticky, like in most Europeans."),
    ],
    "actn3": [
        ("Deine schnellen Muskelfasern bilden dieses Eiweiß nicht. Das betrifft etwa jeden fünften Europäer und macht im Alltag keinen Unterschied.", "Your fast muscle fibres do not make this protein. This is true for about one in five Europeans and makes no difference in daily life."),
        ("Deine schnellen Muskelfasern bilden dieses Eiweiß, wie bei den meisten Menschen.", "Your fast muscle fibres make this protein, like in most people."),
    ],
    "bitter": [
        ("Du schmeckst bestimmte Bitterstoffe wahrscheinlich stark. Rosenkohl oder Brokkoli können dir bitterer vorkommen als anderen.", "You probably taste certain bitter substances strongly. Brussels sprouts or broccoli may seem more bitter to you than to others."),
        ("Du schmeckst diesen Bitterstoff wahrscheinlich kaum.", "You probably hardly taste this bitter substance."),
    ],
}

BITTER_MIDDLE = ("Du schmeckst diesen Bitterstoff wahrscheinlich mittelstark.", "You probably taste this bitter substance moderately.")


def cyp_texts(trait, outcome):
    """Plain meaning for the two-marker pharmacogenes from the copy counts."""
    # Conclusions read "GENE: *A-Marker ×n, *B-Marker ×m".
    import re

    counts = [int(n) for n in re.findall(r"×(\d)", outcome["conclusion"])]
    a, b = counts
    total = a + b
    if total > 2:
        return (
            "Die Kopienzahlen passen nicht zu zwei Genkopien. Das Ergebnis sollte im Labor überprüft werden.",
            "The copy counts do not fit two gene copies. The result should be checked in a lab.",
        )
    if trait == "cyp2c9":
        if total == 0:
            return ("Dein Enzym arbeitet wahrscheinlich normal schnell.", "Your enzyme probably works at normal speed.")
        if total == 1 or (a == 2 and b == 0):
            return ("Dein Enzym arbeitet wahrscheinlich langsamer. Manche Medikamente wirken dann stärker; oft passt eine niedrigere Dosis.", "Your enzyme probably works more slowly. Some medicines then act more strongly; a lower dose often suits.")
        return ("Dein Enzym arbeitet wahrscheinlich deutlich langsamer. Manche Medikamente wirken dann viel stärker; die Dosis muss oft deutlich niedriger sein.", "Your enzyme probably works much more slowly. Some medicines then act much more strongly; the dose often has to be clearly lower.")
    if trait == "cyp2c19":
        star2, star17 = a, b
        if star2 == 0 and star17 == 0:
            return ("Dein Enzym arbeitet wahrscheinlich normal schnell.", "Your enzyme probably works at normal speed.")
        if star2 == 0 and star17 == 1:
            return ("Dein Enzym arbeitet wahrscheinlich etwas schneller. Magenschutz-Mittel wirken dann manchmal schwächer.", "Your enzyme probably works a little faster. Stomach-acid medicines then sometimes work less well.")
        if star2 == 0 and star17 == 2:
            return ("Dein Enzym arbeitet wahrscheinlich sehr schnell. Manche Medikamente werden zu schnell abgebaut und wirken schwächer.", "Your enzyme probably works very fast. Some medicines are broken down too quickly and work less well.")
        if star2 == 2:
            return ("Dein Enzym arbeitet wahrscheinlich kaum. Clopidogrel wirkt dann oft nicht ausreichend; Ärzte wählen meist ein anderes Mittel.", "Your enzyme probably hardly works. Clopidogrel then often does not work well enough; doctors usually choose another medicine.")
        return ("Dein Enzym arbeitet wahrscheinlich langsamer. Clopidogrel wirkt dann oft schwächer.", "Your enzyme probably works more slowly. Clopidogrel then often works less well.")
    if trait == "tpmt":
        if total == 0:
            return ("Dein Enzym arbeitet wahrscheinlich normal.", "Your enzyme probably works normally.")
        if a == 1 and b == 1:
            return ("Du trägst wahrscheinlich eine Kopie der häufigsten Variante (*3A), dein Enzym arbeitet dann langsamer. Thiopurine werden meist niedriger dosiert.", "You probably carry one copy of the most common variant (*3A); your enzyme then works more slowly. Thiopurines are usually given at a lower dose.")
        if total == 1:
            return ("Dein Enzym arbeitet wahrscheinlich langsamer. Thiopurine werden meist niedriger dosiert.", "Your enzyme probably works more slowly. Thiopurines are usually given at a lower dose.")
        return ("Dein Enzym arbeitet wahrscheinlich kaum. Thiopurine müssen dann stark reduziert oder ersetzt werden. Das muss im Labor bestätigt werden.", "Your enzyme probably hardly works. Thiopurines then have to be greatly reduced or replaced. This must be confirmed in a lab.")
    raise ValueError(trait)


APOE = [
    ("Du hast den häufigsten Typ (ε3/ε3). Er gilt als Vergleichsmaßstab, dein Alzheimer-Risiko ist von hier aus durchschnittlich.", "You have the most common type (ε3/ε3). It is the reference type; from this, your Alzheimer's risk is average."),
    ("Du hast eine Kopie von ε2. Sie ist im Mittel mit einem etwas niedrigeren Alzheimer-Risiko verbunden.", "You carry one copy of ε2. On average it is linked to a slightly lower Alzheimer's risk."),
    ("Du hast zwei Kopien von ε2. Das Alzheimer-Risiko ist eher niedriger; selten kommt eine Störung der Blutfette dazu, die sich messen lässt.", "You carry two copies of ε2. The Alzheimer's risk tends to be lower; rarely a blood-fat disorder occurs, which can be measured."),
    ("Du hast eine Kopie von ε4. Das erhöht das Alzheimer-Risiko im Alter, aber viele Träger erkranken nie.", "You carry one copy of ε4. This raises the risk of Alzheimer's in old age, but many carriers never get it."),
    ("Du hast zwei Kopien von ε4. Das Alzheimer-Risiko im Alter ist deutlich erhöht, aber nicht sicher. Eine genetische Beratung hilft, das einzuordnen.", "You carry two copies of ε4. The risk of Alzheimer's in old age is clearly raised, but not certain. Genetic counselling helps to put this in context."),
]


def main():
    starter_path = ROOT / "catalog/starter.json"
    strings_path = ROOT / "catalog/result-strings.json"
    starter = json.loads(starter_path.read_text())
    strings = json.loads(strings_path.read_text())

    def add(de, en):
        if strings.get(de, en) != en:
            raise SystemExit(f"Conflicting translation for: {de}")
        strings[de] = en
        return de

    add(BITTER_MIDDLE[0], BITTER_MIDDLE[1])
    seen = set()
    for trait in starter["traits"]:
        tid = trait["id"]
        if tid not in TEXTS:
            raise SystemExit(f"No plain-language text for {tid}")
        seen.add(tid)
        about_de, about_en, action_de, action_en, copies = TEXTS[tid]
        trait["plain"] = {"about": add(about_de, about_en), "action": add(action_de, action_en)}
        effect = trait.get("effect")
        if bool(effect) != bool(copies):
            raise SystemExit(f"{tid}: effect texts do not match the rule")
        if effect:
            effect["plain"] = [add(de, en) for de, en in copies]
        outcomes = trait.get("outcomes", [])
        if tid in OUTCOMES:
            if len(OUTCOMES[tid]) != len(outcomes):
                raise SystemExit(f"{tid}: outcome count")
            for outcome, (de, en) in zip(outcomes, OUTCOMES[tid]):
                outcome["plain"] = add(de, en)
        elif tid == "apoe":
            for outcome, (de, en) in zip(outcomes, APOE, strict=True):
                outcome["plain"] = add(de, en)
        elif tid in ("cyp2c9", "cyp2c19", "tpmt"):
            for outcome in outcomes:
                outcome["plain"] = add(*cyp_texts(tid, outcome))
        elif outcomes:
            raise SystemExit(f"{tid}: outcomes without plain texts")
    if seen != set(TEXTS):
        raise SystemExit(f"Unknown ids: {set(TEXTS) - seen}")
    starter_path.write_text(json.dumps(starter, ensure_ascii=False, indent=2) + "\n")
    strings_path.write_text(json.dumps(strings, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(seen)} rules, {len(strings)} translations")


if __name__ == "__main__":
    main()
