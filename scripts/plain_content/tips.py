"""Recommendations that depend on the personal result.

`TIPS` maps a rule id to its area and to tips keyed by the German result
headline. Results without a tip need no action. Areas:
medicines, prevention, nutrition, everyday.
"""

MED = (
    " Ändere oder setze Medikamente nie selbst ab.",
    " Never change or stop a medicine on your own.",
)


def med(de, en):
    return (de + MED[0], en + MED[1])


TIPS = {
    # Nutrition
    "lactase": ("nutrition", {
        "Du verträgst Milch als Erwachsener wahrscheinlich schlechter": (
            "Achte darauf, wie dein Bauch auf Milch reagiert. Bei Blähungen helfen laktosefreie Milch, Joghurt und Hartkäse. Für Kalzium eignen sich auch grünes Gemüse, Mineralwasser mit viel Kalzium und angereicherte Pflanzendrinks.",
            "Notice how your stomach reacts to milk. If you get bloated, lactose-free milk, yoghurt and hard cheese help. For calcium, green vegetables, calcium-rich mineral water and fortified plant drinks also work."),
    }),
    "alcohol": ("nutrition", {
        "Du wirst nach Alkohol wahrscheinlich rot": (
            "Trink wenig Alkohol oder keinen. Bei dir staut sich das giftige Acetaldehyd; wer trotzdem regelmäßig trinkt, hat ein deutlich höheres Risiko für Speiseröhrenkrebs. Die Rötung ist ein Warnsignal, kein harmloser Schönheitsfehler.",
            "Drink little or no alcohol. Toxic acetaldehyde builds up in your body; people with this result who drink regularly have a clearly higher risk of oesophageal cancer. The flush is a warning sign, not a harmless cosmetic issue."),
        "Du verträgst Alkohol wahrscheinlich sehr schlecht": (
            "Verzichte am besten ganz auf Alkohol. Schon kleine Mengen führen bei dir zu starker Rötung, Herzrasen und Übelkeit, weil dein Körper Acetaldehyd kaum abbauen kann.",
            "It is best to avoid alcohol completely. Even small amounts cause strong flushing, a racing heart and nausea, because your body can hardly break down acetaldehyde."),
    }),
    "caffeine": ("nutrition", {
        "Eher langsamer Koffein-Abbau": (
            "Trink Kaffee lieber am Vormittag und höchstens zwei bis drei Tassen am Tag. Bei langsamem Abbau wirkt Koffein länger und kann den Schlaf stören.",
            "Prefer coffee in the morning and keep to two or three cups a day at most. With slow breakdown, caffeine acts longer and can disturb your sleep."),
    }),
    "adora2a-caffeine-anxiety": ("nutrition", {
        "Kaffee macht dich eher unruhig": (
            "Wenn dich Kaffee nervös macht, probier kleinere Tassen, Tee oder entkoffeinierten Kaffee. Vor Prüfungen oder Gesprächen lieber weniger Koffein.",
            "If coffee makes you jittery, try smaller cups, tea or decaf. Before exams or important talks, have less caffeine."),
    }),
    "gc-vitamin-d": ("nutrition", {
        "Vitamin D im Mittel etwas niedriger": (
            "Geh im Sommer regelmäßig ins Tageslicht und iss zweimal pro Woche fetten Fisch. Ob dir Vitamin D fehlt, zeigt nur ein Bluttest; ein Präparat nimm nach Rücksprache mit deiner Ärztin oder deinem Arzt.",
            "Get regular daylight in summer and eat oily fish twice a week. Only a blood test shows whether you lack vitamin D; take a supplement after talking to your doctor."),
    }),
    "bco1-beta-carotene": ("nutrition", {
        "Etwas geringere Umwandlung in Vitamin A": (
            "Iss neben Karotten und Spinat auch fertiges Vitamin A aus Eiern, Milchprodukten oder gelegentlich Leber, besonders wenn du vegetarisch lebst.",
            "Besides carrots and spinach, also eat ready-made vitamin A from eggs, dairy or occasionally liver, especially if you are vegetarian."),
        "Geringere Umwandlung in Vitamin A": (
            "Verlass dich nicht nur auf Beta-Carotin aus Gemüse. Eier, Milchprodukte und gelegentlich Leber liefern fertiges Vitamin A. Bei veganer Ernährung lohnt ein Gespräch über die Versorgung.",
            "Do not rely only on beta-carotene from vegetables. Eggs, dairy and occasionally liver provide ready-made vitamin A. On a vegan diet, it is worth discussing your intake."),
    }),
    "fads1-omega": ("nutrition", {
        "Geringerer Umbau pflanzlicher Fettsäuren": (
            "Leinöl und Walnüsse allein reichen dir vielleicht nicht. Iss ein- bis zweimal pro Woche fetten Fisch wie Lachs, Hering oder Makrele; bei veganer Ernährung gibt es Algenöl.",
            "Flaxseed oil and walnuts alone may not be enough for you. Eat oily fish such as salmon, herring or mackerel once or twice a week; on a vegan diet, algae oil is an option."),
    }),
    "fto-weight": ("nutrition", {
        "Zwei Kopien: im Mittel etwa 3 kg mehr": (
            "Die Variante wirkt vor allem über mehr Hunger. Bewegung schwächt ihren Effekt in Studien um gut ein Viertel ab: Plane täglich Bewegung ein und iss eiweiß- und ballaststoffreich, das sättigt länger.",
            "The variant acts mainly through more hunger. In studies, exercise weakens its effect by over a quarter: plan daily activity and eat protein- and fibre-rich food, which keeps you full longer."),
    }),
    # Everyday and sport
    "actn3": ("everyday", {
        "Deine schnellen Muskelfasern bilden kein Alpha-Actinin-3": (
            "Ausdauersport passt gut zu deinen Muskeln. Wenn du Kraft und Schnelligkeit aufbauen willst, geht das trotzdem mit Training, nur der Weg ist etwas länger.",
            "Endurance sport suits your muscles well. If you want to build strength and speed, training still works; the path is just a little longer."),
    }),
    "mc1r-red-hair": ("everyday", {
        "Eine Kopie einer Rothaar-Variante": (
            "Deine Haut ist wahrscheinlich sonnenempfindlicher. Nutze Sonnencreme mit hohem Schutzfaktor und lass Muttermale regelmäßig ansehen.",
            "Your skin is probably more sensitive to the sun. Use high-factor sunscreen and have your moles checked regularly."),
        "Zwei Kopien einer Rothaar-Variante": (
            "Deine Haut bräunt kaum und verbrennt schnell. Sonnencreme mit Faktor 50, Kleidung und Schatten sind für dich besonders wichtig; lass deine Haut regelmäßig ärztlich ansehen.",
            "Your skin hardly tans and burns quickly. SPF 50, clothing and shade are especially important for you; have your skin checked by a doctor regularly."),
    }),
    "mc1r-r160w": ("everyday", {
        "Eine Kopie einer Rothaar-Variante": (
            "Deine Haut ist wahrscheinlich sonnenempfindlicher. Nutze Sonnencreme mit hohem Schutzfaktor und lass Muttermale regelmäßig ansehen.",
            "Your skin is probably more sensitive to the sun. Use high-factor sunscreen and have your moles checked regularly."),
        "Zwei Kopien einer Rothaar-Variante": (
            "Deine Haut bräunt kaum und verbrennt schnell. Sonnencreme mit Faktor 50, Kleidung und Schatten sind für dich besonders wichtig; lass deine Haut regelmäßig ärztlich ansehen.",
            "Your skin hardly tans and burns quickly. SPF 50, clothing and shade are especially important for you; have your skin checked by a doctor regularly."),
    }),
    "irf4-freckles": ("everyday", {
        "Starke Tendenz zu Sommersprossen": (
            "Sommersprossen sind ein Zeichen für sonnenempfindliche Haut. Schütz dich im Sommer gut und lass auffällige Muttermale ansehen.",
            "Freckles are a sign of sun-sensitive skin. Protect yourself well in summer and have unusual moles checked."),
    }),
    "comt-val158met": ("everyday", {
        "Zwei Kopien der langsamen Form (Met/Met)": (
            "Achte auf Pausen und Schlaf, wenn der Druck steigt. Studien deuten an, dass Menschen mit diesem Typ unter Stress eher an Konzentration verlieren; der Effekt ist aber klein.",
            "Take breaks and get enough sleep when pressure rises. Studies suggest people with this type lose some focus under stress; the effect is small, though."),
    }),
    # Prevention
    "diabetes": ("prevention", {
        "Leicht erhöhtes Diabetesrisiko": (
            "Bewegung, ein gesundes Gewicht und wenig Zucker senken dein Risiko deutlich stärker, als die Variante es erhöht. Lass deinen Blutzucker bei der Vorsorgeuntersuchung regelmäßig messen.",
            "Exercise, a healthy weight and little sugar lower your risk far more than the variant raises it. Have your blood sugar measured regularly at your check-ups."),
        "Erhöhtes Diabetesrisiko": (
            "Bewegung, ein gesundes Gewicht und wenig Zucker senken dein Risiko deutlich. Lass deinen Blutzucker (HbA1c) bei jeder Vorsorgeuntersuchung messen.",
            "Exercise, a healthy weight and little sugar clearly lower your risk. Have your blood sugar (HbA1c) measured at every check-up."),
    }),
    "iron": ("prevention", {
        "Erbliche Anlage für Eisenüberladung": (
            "Lass Ferritin und Transferrinsättigung im Blut messen, auch ohne Beschwerden. Zu viel Eisen lässt sich mit Blutspenden oder Aderlass gut behandeln. Nimm keine Eisenpräparate ohne ärztlichen Rat.",
            "Have your ferritin and transferrin saturation measured, even without symptoms. Too much iron is easy to treat by giving blood. Do not take iron supplements without medical advice."),
    }),
    "clotting-study": ("prevention", {
        "Faktor-V-Leiden: eine Kopie": (
            "Erwähne das Ergebnis vor Operationen, langen Flügen, bei der Pille und in der Schwangerschaft. Bewegung, viel trinken und Kompressionsstrümpfe auf Langstreckenflügen beugen Thrombosen vor.",
            "Mention the result before surgery, long flights, when taking the pill and in pregnancy. Moving, drinking plenty and compression stockings on long-haul flights help prevent clots."),
        "Faktor-V-Leiden: zwei Kopien": (
            "Lass das Ergebnis im Labor bestätigen und besprich es mit deiner Ärztin oder deinem Arzt, vor allem vor Operationen, bei der Pille und in der Schwangerschaft.",
            "Have the result confirmed in a lab and discuss it with your doctor, especially before surgery, when taking the pill and in pregnancy."),
    }),
    "prothrombin": ("prevention", {
        "Prothrombin-Mutation: eine Kopie": (
            "Erwähne das Ergebnis vor Operationen, langen Flügen, bei der Pille und in der Schwangerschaft. Bewegung und ausreichend Trinken beugen Thrombosen vor.",
            "Mention the result before surgery, long flights, when taking the pill and in pregnancy. Moving and drinking enough help prevent clots."),
        "Prothrombin-Mutation: zwei Kopien": (
            "Lass das Ergebnis im Labor bestätigen und besprich es mit deiner Ärztin oder deinem Arzt, vor allem vor Operationen, bei der Pille und in der Schwangerschaft.",
            "Have the result confirmed in a lab and discuss it with your doctor, especially before surgery, when taking the pill and in pregnancy."),
    }),
    "apoe": ("prevention", {
        "ε3/ε4: erhöhtes Alzheimer-Risiko": (
            "Was dem Herz guttut, schützt auch das Gehirn: Bewegung, Blutdruck und Cholesterin im Griff, nicht rauchen, gutes Hören und soziale Kontakte. Wenn dich das Ergebnis belastet, hilft eine genetische Beratung.",
            "What is good for the heart also protects the brain: exercise, keeping blood pressure and cholesterol in check, not smoking, good hearing and social contact. If the result worries you, genetic counselling helps."),
        "ε4/ε4: deutlich erhöhtes Alzheimer-Risiko": (
            "Sprich mit einer genetischen Beratungsstelle, bevor du weitere Schlüsse ziehst. Bewegung, Blutdruck, nicht rauchen, gutes Hören und soziale Kontakte senken das Risiko auch bei diesem Typ.",
            "Talk to a genetic counselling service before drawing further conclusions. Exercise, blood pressure control, not smoking, good hearing and social contact lower the risk even with this type."),
    }),
    "chrna5-nicotine": ("prevention", {
        "Eine Kopie: bei Rauchenden etwas mehr Zigaretten": (
            "Wenn du rauchst: Der Ausstieg lohnt sich in jedem Alter. Nikotinersatz und Beratung erhöhen die Erfolgschance deutlich.",
            "If you smoke: quitting pays off at any age. Nicotine replacement and counselling clearly raise the chance of success."),
        "Zwei Kopien: bei Rauchenden stärkere Abhängigkeit": (
            "Wenn du rauchst, fällt dir der Ausstieg vielleicht schwerer. Hol dir Unterstützung: Nikotinersatz, Medikamente und Beratung erhöhen die Erfolgschance deutlich.",
            "If you smoke, quitting may be harder for you. Get support: nicotine replacement, medicines and counselling clearly raise the chance of success."),
    }),
    "cad-9p21": ("prevention", {
        "Eine Kopie: leicht erhöhtes Herzrisiko": (
            "Lass Blutdruck und Cholesterin regelmäßig messen und beweg dich. Diese Faktoren zählen viel mehr als die Variante.",
            "Have your blood pressure and cholesterol measured regularly and stay active. These factors matter much more than the variant."),
        "Zwei Kopien: moderat erhöhtes Herzrisiko": (
            "Lass Blutdruck, Cholesterin und Blutzucker regelmäßig messen, nicht rauchen und beweg dich. So senkst du dein Herzrisiko stärker, als die Variante es erhöht.",
            "Have your blood pressure, cholesterol and blood sugar measured regularly, do not smoke and stay active. That lowers your heart risk more than the variant raises it."),
    }),
    "pitx2-atrial-fibrillation": ("prevention", {
        "Eine Kopie: höheres Risiko für Vorhofflimmern": (
            "Achte auf Herzstolpern oder unregelmäßigen Puls und lass das abklären. Wenig Alkohol und ein normaler Blutdruck senken das Risiko.",
            "Watch for palpitations or an irregular pulse and have them checked. Little alcohol and normal blood pressure lower the risk."),
        "Zwei Kopien: deutlich höheres Risiko für Vorhofflimmern": (
            "Taste ab und zu deinen Puls oder nutze eine Uhr mit EKG. Bei unregelmäßigem Herzschlag geh zum Arzt. Wenig Alkohol und ein normaler Blutdruck senken das Risiko.",
            "Check your pulse now and then or use a watch with ECG. With an irregular heartbeat, see a doctor. Little alcohol and normal blood pressure lower the risk."),
    }),
    "lpa-lipoprotein-a": ("prevention", {
        "Lp(a) wahrscheinlich erhöht": (
            "Lass einmal im Leben deinen Lipoprotein(a)-Wert im Blut messen. Ist er hoch, achtet deine Ärztin oder dein Arzt besonders auf die übrigen Herzwerte.",
            "Have your lipoprotein(a) measured once in your life. If it is high, your doctor will pay extra attention to your other heart values."),
        "Lp(a) wahrscheinlich deutlich erhöht": (
            "Lass deinen Lipoprotein(a)-Wert im Blut messen und sprich mit deiner Ärztin oder deinem Arzt darüber. Ein hoher Wert macht es wichtiger, Cholesterin und Blutdruck gut einzustellen.",
            "Have your lipoprotein(a) measured and discuss it with your doctor. A high value makes it more important to keep cholesterol and blood pressure well controlled."),
    }),
    "serpina1-pi-z": ("prevention", {
        "Trägerin oder Träger der Z-Variante": (
            "Rauch nicht und meide Staub und Dämpfe, denn deine Lunge ist etwas weniger geschützt. Für Kinderwunsch: Ist auch der Partner Träger, kann ein Kind zwei Kopien erben.",
            "Do not smoke and avoid dust and fumes, because your lungs are a little less protected. When planning children: if your partner is a carrier too, a child can inherit two copies."),
        "Zwei Kopien: wahrscheinlich schwerer Mangel": (
            "Lass den Alpha-1-Antitrypsin-Spiegel im Blut messen und deine Lunge und Leber untersuchen. Rauch auf keinen Fall. Bei bestätigtem Mangel gibt es eine Behandlung.",
            "Have your alpha-1 antitrypsin level measured and your lungs and liver checked. Do not smoke under any circumstances. A confirmed deficiency can be treated."),
    }),
    "cfh-y402h": ("prevention", {
        "Zwei Kopien: deutlich höheres Risiko für Makuladegeneration": (
            "Rauch nicht, schütz deine Augen vor starker Sonne und iss viel grünes Blattgemüse. Lass ab 50 regelmäßig deine Netzhaut beim Augenarzt ansehen.",
            "Do not smoke, protect your eyes from strong sun and eat plenty of leafy greens. From 50, have your retina checked regularly by an eye doctor."),
    }),
    "arms2-a69s": ("prevention", {
        "Zwei Kopien: deutlich höheres Risiko für Makuladegeneration": (
            "Rauch nicht, schütz deine Augen vor starker Sonne und iss viel grünes Blattgemüse. Lass ab 50 regelmäßig deine Netzhaut beim Augenarzt ansehen.",
            "Do not smoke, protect your eyes from strong sun and eat plenty of leafy greens. From 50, have your retina checked regularly by an eye doctor."),
    }),
    "hla-dq2-celiac": ("prevention", {
        "Wahrscheinlich eine Kopie HLA-DQ2.5": (
            "Nur bei Beschwerden wie Durchfall, Bauchschmerzen oder Eisenmangel: Lass Zöliakie-Antikörper bestimmen, solange du noch Gluten isst. Ohne Beschwerden ist nichts zu tun.",
            "Only with symptoms such as diarrhoea, stomach pain or iron deficiency: have coeliac antibodies tested while you still eat gluten. Without symptoms, nothing to do."),
        "Wahrscheinlich zwei Kopien HLA-DQ2.5": (
            "Bei Beschwerden wie Durchfall, Bauchschmerzen, Müdigkeit oder Eisenmangel lass Zöliakie-Antikörper bestimmen, solange du noch Gluten isst. Lass Gluten nicht vor dem Test weg.",
            "With symptoms such as diarrhoea, stomach pain, tiredness or iron deficiency, have coeliac antibodies tested while you still eat gluten. Do not cut out gluten before the test."),
    }),
    "hla-b27": ("prevention", {
        "Wahrscheinlich HLA-B27": (
            "Wenn du länger als drei Monate Rückenschmerzen hast, die nachts oder morgens schlimmer sind und bei Bewegung besser werden, erwähne das Ergebnis beim Arzt.",
            "If you have back pain for more than three months that is worse at night or in the morning and better with movement, mention the result to your doctor."),
        "Wahrscheinlich zwei Kopien HLA-B27": (
            "Wenn du länger als drei Monate Rückenschmerzen hast, die nachts oder morgens schlimmer sind und bei Bewegung besser werden, erwähne das Ergebnis beim Arzt.",
            "If you have back pain for more than three months that is worse at night or in the morning and better with movement, mention the result to your doctor."),
    }),
    "abcg2-urate": ("prevention", {
        "Zwei Kopien: Harnsäure deutlich höher": (
            "Lass deine Harnsäure im Blut messen. Viel Wasser, wenig Bier, Fleisch und süße Limonaden senken sie.",
            "Have your uric acid measured. Plenty of water and little beer, meat and sugary soft drinks lower it."),
    }),
    # Medicines
    "slco": ("medicines", {
        "Etwas höheres Risiko für Muskelbeschwerden unter Statinen": med(
            "Wenn du ein Statin bekommst und Muskelschmerzen hast, erwähne das Ergebnis. Oft hilft ein anderes Statin oder eine niedrigere Dosis.",
            "If you take a statin and get muscle pain, mention the result. Another statin or a lower dose often helps."),
        "Deutlich höheres Risiko für Muskelbeschwerden unter Statinen": med(
            "Zeig das Ergebnis, bevor du ein Statin bekommst. Leitlinien empfehlen bei diesem Typ eine niedrigere Dosis Simvastatin oder ein anderes Statin.",
            "Show the result before you are prescribed a statin. Guidelines recommend a lower simvastatin dose or another statin for this type."),
    }),
    "cyp2c19-clopidogrel": ("medicines", {
        "Clopidogrel könnte schwächer wirken": med(
            "Wenn du nach einem Stent oder Herzinfarkt Clopidogrel bekommen sollst, zeig das Ergebnis. Es gibt Alternativen.",
            "If you are to take clopidogrel after a stent or heart attack, show the result. There are alternatives."),
        "Clopidogrel wirkt wahrscheinlich deutlich schwächer": med(
            "Zeig das Ergebnis, bevor du Clopidogrel bekommst. Leitlinien empfehlen bei diesem Typ meist ein anderes Mittel.",
            "Show the result before you are given clopidogrel. Guidelines usually recommend another medicine for this type."),
    }),
    "cyp2c19": ("medicines", {
        "Kaum Abbau über CYP2C19": med(
            "Zeig das Ergebnis bei jeder neuen Verschreibung, besonders bei Clopidogrel, Antidepressiva und Magenschutz.",
            "Show the result with every new prescription, especially clopidogrel, antidepressants and stomach-acid medicines."),
        "Sehr schneller Abbau über CYP2C19": med(
            "Zeig das Ergebnis, wenn du Antidepressiva oder Magenschutz-Mittel bekommst; manche wirken bei dir schwächer.",
            "Show the result when you are given antidepressants or stomach-acid medicines; some work less well for you."),
        "Langsamerer Abbau über CYP2C19": med(
            "Zeig das Ergebnis, wenn du Clopidogrel oder bestimmte Antidepressiva bekommen sollst.",
            "Show the result if you are to take clopidogrel or certain antidepressants."),
    }),
    "cyp2c9": ("medicines", {
        "Langsamerer Abbau über CYP2C9": med(
            "Zeig das Ergebnis bei Blutverdünnern wie Warfarin, bei Phenytoin und bei Dauereinnahme von Schmerzmitteln wie Ibuprofen.",
            "Show the result for blood thinners such as warfarin, for phenytoin and for long-term use of painkillers such as ibuprofen."),
        "Deutlich langsamerer Abbau über CYP2C9": med(
            "Zeig das Ergebnis bei jeder neuen Verschreibung, besonders bei Warfarin, Phenytoin und Schmerzmitteln wie Ibuprofen; oft ist eine deutlich niedrigere Dosis nötig.",
            "Show the result with every new prescription, especially warfarin, phenytoin and painkillers such as ibuprofen; a clearly lower dose is often needed."),
    }),
    "tpmt": ("medicines", {
        "Verminderte TPMT-Aktivität": med(
            "Wenn du Azathioprin oder Mercaptopurin bekommen sollst, zeig das Ergebnis vorher. Die Dosis wird dann meist reduziert.",
            "If you are to take azathioprine or mercaptopurine, show the result beforehand. The dose is then usually reduced."),
        "Verminderte TPMT-Aktivität (wahrscheinlich *3A)": med(
            "Wenn du Azathioprin oder Mercaptopurin bekommen sollst, zeig das Ergebnis vorher. Die Dosis wird dann meist reduziert.",
            "If you are to take azathioprine or mercaptopurine, show the result beforehand. The dose is then usually reduced."),
        "Kaum TPMT-Aktivität": med(
            "Zeig das Ergebnis unbedingt vor einer Behandlung mit Azathioprin oder Mercaptopurin. Ein Labortest muss es bestätigen.",
            "Be sure to show the result before any treatment with azathioprine or mercaptopurine. A lab test must confirm it."),
    }),
    "nudt15": ("medicines", {
        "Thiopurine werden schlechter vertragen": med(
            "Wenn du Azathioprin oder Mercaptopurin bekommen sollst, zeig das Ergebnis vorher. Die Dosis wird dann meist reduziert.",
            "If you are to take azathioprine or mercaptopurine, show the result beforehand. The dose is then usually reduced."),
        "Thiopurine werden sehr schlecht vertragen": med(
            "Zeig das Ergebnis unbedingt vor einer Behandlung mit Azathioprin oder Mercaptopurin. Ein Labortest muss es bestätigen.",
            "Be sure to show the result before any treatment with azathioprine or mercaptopurine. A lab test must confirm it."),
    }),
    "dpyd-splice-fluoropyrimidines": ("medicines", {
        "DPYD*2A: eine Kopie": med(
            "Wichtig vor einer Chemotherapie mit 5-FU oder Capecitabin: Zeig das Ergebnis dem Behandlungsteam. Die Startdosis wird dann meist halbiert.",
            "Important before chemotherapy with 5-FU or capecitabine: show the result to the care team. The starting dose is then usually halved."),
        "DPYD*2A: zwei Kopien": med(
            "Wichtig vor einer Chemotherapie mit 5-FU oder Capecitabin: Zeig das Ergebnis dem Behandlungsteam. Diese Mittel sind dann meist nicht geeignet.",
            "Important before chemotherapy with 5-FU or capecitabine: show the result to the care team. These medicines are then usually not suitable."),
    }),
    "dpyd-ile560ser-fluoropyrimidines": ("medicines", {
        "DPYD*13: eine Kopie": med(
            "Wichtig vor einer Chemotherapie mit 5-FU oder Capecitabin: Zeig das Ergebnis dem Behandlungsteam. Die Startdosis wird dann meist halbiert.",
            "Important before chemotherapy with 5-FU or capecitabine: show the result to the care team. The starting dose is then usually halved."),
        "DPYD*13: zwei Kopien": med(
            "Wichtig vor einer Chemotherapie mit 5-FU oder Capecitabin: Zeig das Ergebnis dem Behandlungsteam. Diese Mittel sind dann meist nicht geeignet.",
            "Important before chemotherapy with 5-FU or capecitabine: show the result to the care team. These medicines are then usually not suitable."),
    }),
    "cyp3a5-tacrolimus": ("medicines", {
        "Du bildest CYP3A5": med(
            "Nur wichtig nach einer Organtransplantation: Zeig das Ergebnis, wenn du Tacrolimus bekommst. Oft ist eine höhere Startdosis nötig.",
            "Only relevant after an organ transplant: show the result if you take tacrolimus. A higher starting dose is often needed."),
        "Du bildest CYP3A5 teilweise": med(
            "Nur wichtig nach einer Organtransplantation: Zeig das Ergebnis, wenn du Tacrolimus bekommst. Oft ist eine höhere Startdosis nötig.",
            "Only relevant after an organ transplant: show the result if you take tacrolimus. A higher starting dose is often needed."),
    }),
    "vkorc1": ("medicines", {
        "Erhöhte Empfindlichkeit für Blutverdünner": med(
            "Wenn du Warfarin oder Phenprocoumon (Marcumar) bekommst, zeig das Ergebnis. Du brauchst wahrscheinlich eine niedrigere Dosis.",
            "If you take warfarin or phenprocoumon, show the result. You probably need a lower dose."),
        "Stark erhöhte Empfindlichkeit für Blutverdünner": med(
            "Zeig das Ergebnis, bevor du Warfarin oder Phenprocoumon (Marcumar) bekommst. Du brauchst wahrscheinlich eine deutlich niedrigere Dosis.",
            "Show the result before you take warfarin or phenprocoumon. You probably need a clearly lower dose."),
    }),
    "cyp4f2-warfarin": ("medicines", {
        "Zwei Kopien: wahrscheinlich etwas mehr Warfarin": med(
            "Wenn du Warfarin bekommst, zeig das Ergebnis. Es fließt in manche Dosisrechner ein.",
            "If you take warfarin, show the result. Some dose calculators include it."),
    }),
    "ackr1-duffy-null": ("medicines", {
        "Duffy-null: harmlos weniger Neutrophile": (
            "Wenn ein Blutbild wenige Neutrophile zeigt, erwähne das Ergebnis. Es ist dann oft harmlos, und unnötige Abklärungen oder Therapieabbrüche lassen sich vermeiden.",
            "If a blood count shows few neutrophils, mention the result. It is then often harmless, and needless tests or stopped treatments can be avoided."),
    }),
}

# Catalog 1.9.0
TIPS.update({'hfe-h63d': ('prevention', {'Zwei Kopien H63D, selten etwas mehr Eisen': ('Wenn ohnehin Blut abgenommen wird, lass auch Ferritin und Transferrinsättigung messen. Nimm Eisenpräparate nur nach ärztlichem Rat.', 'When blood is taken anyway, also have ferritin and transferrin saturation measured. Take iron supplements only on medical advice.')}), 'hbb-sickle': ('prevention', {'Wahrscheinlich Sichelzell-Anlage': ('Lass das Ergebnis mit einer Hämoglobin-Analyse im Labor bestätigen, vor allem bei Kinderwunsch. Sind beide Eltern Träger, kann ein Kind die Sichelzellkrankheit erben.', 'Have the result confirmed with a haemoglobin analysis in a lab, especially if you plan to have children. If both parents are carriers, a child can inherit sickle cell disease.'), 'Zwei Kopien HbS: bitte im Labor prüfen': ('Lass das Ergebnis im Labor prüfen und besprich es mit deiner Ärztin oder deinem Arzt.', 'Have the result checked in a lab and discuss it with your doctor.')}), 'serpina1-pi-s': ('prevention', {'Eine Kopie der S-Variante': ('Hast du zusätzlich eine Kopie der Z-Variante, lass den Alpha-1-Antitrypsin-Spiegel im Blut messen. Rauch nicht.', 'If you also carry one copy of the Z variant, have your alpha-1 antitrypsin level measured. Do not smoke.'), 'Zwei Kopien der S-Variante': ('Rauch nicht und schütze deine Lunge vor Staub und Dämpfen.', 'Do not smoke and protect your lungs from dust and fumes.')}), 'bche-atypical': ('medicines', {'Eine Kopie der atypischen Variante': ('Sag vor einer Narkose, dass du eine Kopie der atypischen Butyrylcholinesterase trägst.', 'Before anaesthesia, say that you carry one copy of the atypical butyrylcholinesterase.'), 'Zwei Kopien: Narkosemittel wirken viel länger': ('Sag vor jeder Narkose, dass Succinylcholin und Mivacurium bei dir sehr lange wirken können. Ein Bluttest kann das bestätigen; ein Notfallausweis hilft.', 'Before any anaesthesia, say that succinylcholine and mivacurium can act for a very long time in you. A blood test can confirm it; an emergency card helps.')}), 'cyp2b6': ('medicines', {'Langsamerer Abbau über CYP2B6': ('Zeig das Ergebnis, wenn du Efavirenz oder Methadon bekommen sollst. Ändere oder setze Medikamente nie selbst ab.', 'Show the result if you are to receive efavirenz or methadone. Never change or stop a medicine on your own.'), 'Deutlich langsamerer Abbau über CYP2B6': ('Zeig das Ergebnis, wenn du Efavirenz oder Methadon bekommen sollst; bei Efavirenz passt oft eine niedrigere Dosis. Ändere oder setze Medikamente nie selbst ab.', 'Show the result if you are to receive efavirenz or methadone; with efavirenz a lower dose often suits. Never change or stop a medicine on your own.')}), 'hla-b5701': ('medicines', {'Wahrscheinlich HLA-B*57:01': ('Erwähne das Ergebnis, wenn du Abacavir oder Flucloxacillin bekommen sollst. Ändere oder setze Medikamente nie selbst ab.', 'Mention the result if you are to receive abacavir or flucloxacillin. Never change or stop a medicine on your own.'), 'Wahrscheinlich HLA-B*57:01, zwei Kopien': ('Erwähne das Ergebnis, wenn du Abacavir oder Flucloxacillin bekommen sollst. Ändere oder setze Medikamente nie selbst ab.', 'Mention the result if you are to receive abacavir or flucloxacillin. Never change or stop a medicine on your own.')})})
TIPS["nat2"] = ("medicines", {
    'Langsamer Acetylierer (NAT2)': ('Zeig das Ergebnis, wenn du Isoniazid, Hydralazin oder Sulfasalazin bekommen sollst; oft passt eine niedrigere Dosis. Ändere oder setze Medikamente nie selbst ab.', 'Show the result if you are to receive isoniazid, hydralazine or sulfasalazine; a lower dose often suits. Never change or stop a medicine on your own.'),
    'Wahrscheinlich langsamer Acetylierer (NAT2)': ('Zeig das Ergebnis, wenn du Isoniazid, Hydralazin oder Sulfasalazin bekommen sollst; oft passt eine niedrigere Dosis. Ändere oder setze Medikamente nie selbst ab.', 'Show the result if you are to receive isoniazid, hydralazine or sulfasalazine; a lower dose often suits. Never change or stop a medicine on your own.'),
})

# Rules added in catalog 2.0.0.
TIPS.update({
    "g6pd": ("medicines", {
        "Eine X-Kopie mit G6PD-Mangel-Variante": med(
            "Lass die G6PD-Aktivität im Blut messen. Zeig das Ergebnis, bevor du Rasburicase, Primaquin oder Dapson bekommst.",
            "Have the G6PD activity measured in the blood. Show the result before you receive rasburicase, primaquine or dapsone."),
        "Deutlich weniger G6PD-Aktivität wahrscheinlich": med(
            "Lass den G6PD-Mangel mit einem Bluttest bestätigen. Zeig das Ergebnis vor jedem neuen Medikament, vor allem bei Rasburicase, Primaquin, Tafenoquin oder Dapson, und meide Saubohnen.",
            "Have the G6PD deficiency confirmed with a blood test. Show the result before any new medicine, above all rasburicase, primaquine, tafenoquine or dapsone, and avoid fava beans."),
    }),
    "apol1": ("prevention", {
        "Zwei APOL1-Risikovarianten": (
            "Lass bei der Vorsorge Kreatinin, eGFR und Eiweiß im Urin messen und halte deinen Blutdruck im Blick. Sprich mit deiner Ärztin oder deinem Arzt über das Ergebnis.",
            "At check-ups, have creatinine, eGFR and protein in the urine measured and keep an eye on your blood pressure. Talk to your doctor about the result."),
    }),
    "ar-hair-loss": ("everyday", {
        "Häufige Haarausfall-Form von AR": (
            "Wenn dich beginnender Haarausfall stört, sprich früh mit einer Hautärztin oder einem Hautarzt. Behandlungen wirken am besten, solange noch Haare da sind.",
            "If early hair loss bothers you, talk to a dermatologist early. Treatments work best while the hair is still there."),
    }),
    "dpyd": ("medicines", {
        "Etwas langsamerer DPD-Abbau (Aktivitätswert 1,5)": med(
            "Wichtig vor einer Chemotherapie mit 5-FU oder Capecitabin: Zeig das Ergebnis dem Behandlungsteam. Die Startdosis wird dann meist halbiert.",
            "Important before chemotherapy with 5-FU or capecitabine: show the result to the care team. The starting dose is then usually halved."),
        "Langsamerer DPD-Abbau (Aktivitätswert 1)": med(
            "Wichtig vor einer Chemotherapie mit 5-FU oder Capecitabin: Zeig das Ergebnis dem Behandlungsteam. Die Startdosis wird dann meist halbiert.",
            "Important before chemotherapy with 5-FU or capecitabine: show the result to the care team. The starting dose is then usually halved."),
        "Deutlich langsamerer DPD-Abbau (Aktivitätswert 0,5)": med(
            "Wichtig vor einer Chemotherapie mit 5-FU oder Capecitabin: Zeig das Ergebnis dem Behandlungsteam. Diese Mittel sind dann meist nicht geeignet.",
            "Important before chemotherapy with 5-FU or capecitabine: show the result to the care team. These medicines are then usually not suitable."),
        "Kaum DPD-Abbau (Aktivitätswert 0)": med(
            "Wichtig vor einer Chemotherapie mit 5-FU oder Capecitabin: Zeig das Ergebnis dem Behandlungsteam. Diese Mittel sind dann meist nicht geeignet.",
            "Important before chemotherapy with 5-FU or capecitabine: show the result to the care team. These medicines are then usually not suitable."),
    }),
    "cyp3a5": ("medicines", {
        "Du bildest CYP3A5": TIPS["cyp3a5-tacrolimus"][1]["Du bildest CYP3A5"],
        "Du bildest CYP3A5 teilweise": TIPS["cyp3a5-tacrolimus"][1]["Du bildest CYP3A5 teilweise"],
    }),
    "warfarin": ("medicines", {
        "Erhöhte Empfindlichkeit für Warfarin": med(
            "Wenn du Warfarin bekommen sollst, zeig das Ergebnis vorher. Du brauchst wahrscheinlich eine niedrigere Startdosis.",
            "If you are to take warfarin, show the result beforehand. You probably need a lower starting dose."),
        "Deutlich erhöhte Empfindlichkeit für Warfarin": med(
            "Zeig das Ergebnis, bevor du Warfarin bekommst. Du brauchst wahrscheinlich eine deutlich niedrigere Startdosis.",
            "Show the result before you take warfarin. You probably need a clearly lower starting dose."),
    }),
})

_BLOOD = (
    "Für eine Transfusion zählt nur der Laborbefund. Beim Blutspenden bekommst du einen Ausweis mit Blutgruppe und Rhesusfaktor.",
    "For a transfusion only the lab result counts. When you donate blood you get a card with your blood group and Rhesus factor.",
)
TIPS["abo"] = ("everyday", {h: _BLOOD for h in (
    "Wahrscheinlich Blutgruppe 0", "Wahrscheinlich Blutgruppe A", "Wahrscheinlich Blutgruppe B", "Wahrscheinlich Blutgruppe AB")})
