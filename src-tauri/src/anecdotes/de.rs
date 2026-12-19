// Anekdoten auf Deutsch — getreue Übersetzung von `fr.rs` (Referenztext).

pub const TEXTES: &[(&str, &str)] = &[
    // ─────────────────────────────── France ───────────────────────────────
    ("SS_MALADIE",
        "Die französische Sozialversicherung entsteht durch die Verordnungen vom 4. und 19. Oktober 1945, im \
        Gefolge des Programms des Nationalen Widerstandsrats, „Les Jours heureux“ („Die glücklichen Tage“, \
        März 1944). Der hohe Beamte Pierre Laroque entwirft ihre Architektur; der kommunistische \
        Arbeitsminister Ambroise Croizat baut ihre Kassen 1946 im Eiltempo auf. Das Vorhaben einer \
        Einheitskasse scheitert am Widerstand der niedergelassenen Ärzte, der Mutualité, der bereits \
        bestehenden Systeme und der leitenden Angestellten (cadres), die sich nicht eingliedern lassen \
        wollen: daher das Flickwerk von Systemen, das bis heute besteht. Der eigentliche erste Meilenstein \
        liegt früher: die Sozialversicherungsgesetze von 1928 und 1930."),
    ("SS_VIEILLESSE_PLAF",
        "Das erste Gesetz über die Renten der Arbeiter und Bauern (5. April 1910) setzte das Rentenalter auf \
        65 Jahre fest, als nur wenige Arbeiter es erreichten: Die Gewerkschaft CGT bekämpfte es als „Rente \
        für die Toten“. Das Umlageverfahren setzt sich 1941 unter Vichy mit der Beihilfe für alte \
        Arbeitnehmer durch, 1945 wird es verallgemeinert. Die Rente mit 60 kommt mit der Verordnung vom \
        26. März 1982. Seitdem hat jede Reform an einer Stellschraube gedreht: Balladur (1993, Berechnung \
        auf Basis der 25 besten Jahre statt 10), Fillon (2003), Woerth (2010, 62 Jahre), Touraine (2014, \
        Beitragsdauer), Borne (2023, 64 Jahre, nach monatelangen Demonstrationen per Artikel 49.3 \
        durchgesetzt)."),
    ("SS_VIEILLESSE_DEPLAF",
        "An die Renten zu rühren, ist die brisanteste Reform des Landes geblieben. Am 26. August 1995 \
        tritt Alain Madelin, der Wirtschaftsminister, der die Renten des öffentlichen Dienstes an \
        die der Privatwirtschaft angleichen wollte, zurück. Am 15. November 1995 stellt \
        Premierminister Alain Juppé der Nationalversammlung seinen Reformplan für die Sécurité \
        sociale vor, darunter die Anhebung von 37,5 auf 40 Beitragsjahre für die Beamten; er hatte \
        sich bereits am 6. Juli, mitten in der Affäre um seine Wohnung, „droit dans [ses] bottes“ \
        genannt. Nach drei Wochen Streik der Eisenbahner und des Verkehrswesens und massiven \
        Demonstrationen setzt er am 10. Dezember die Reform der Sondersysteme aus und verzichtet \
        dann am 15. Dezember auf die 40 Beitragsjahre im öffentlichen Dienst."),
    ("FAMILLE",
        "Das Kindergeld entstand aus Initiativen der Arbeitgeber: Während des Ersten Weltkriegs zahlen \
        Industrielle einen „Familienzuschlag“ zum Lohn und organisieren sich dann in Ausgleichskassen, \
        damit kein Arbeitgeber dafür bestraft wird, Familienväter einzustellen. Das Landry-Gesetz vom \
        11. März 1932 macht die Mitgliedschaft in Industrie und Handel zur Pflicht; der Code de la famille \
        von 1939 verschärft die bevölkerungspolitische Ausrichtung. Die Universalität, ein Grundsatz von \
        1945, wurde 2015 durch die einkommensabhängige Staffelung des Kindergelds durchbrochen, gegen den \
        Rat der Familienverbände."),
    ("AT_MP",
        "Vor 1898 musste ein verletzter Arbeiter vor Gericht das Verschulden seines Arbeitgebers beweisen: \
        also so gut wie nie mit Erfolg. Es bedurfte achtzehn Jahre parlamentarischen Hin und Hers, seit dem \
        1880 eingebrachten Antrag von Martin Nadaud, einem ehemaligen Maurer aus der Creuse, der Abgeordneter \
        geworden war, um den Kompromiss des Gesetzes vom 9. April 1898 zu erringen: automatische \
        Entschädigung, aber pauschal. Das Gesetz vom 25. Oktober 1919 dehnt sie auf die ersten \
        Berufskrankheiten aus, etwa die Bleivergiftung. Der Asbestskandal — Asbest ist in Frankreich seit \
        dem 1. Januar 1997 verboten — führte im Jahr 2000 zur Gründung eines eigenen Entschädigungsfonds, \
        des FIVA."),
    ("CSG_DEDUCTIBLE",
        "Die CSG ist das Werk von Premierminister Michel Rocard, im Haushaltsgesetz für 1991: 1,1 % auf fast \
        alle Einkünfte, auch Kapitalerträge. Der Text wird per Artikel 49.3 durchgesetzt, und der folgende \
        Misstrauensantrag verfehlt die Mehrheit um nur fünf Stimmen. Steuer oder Beitrag? Die juristische \
        Debatte dauerte Jahre; der Europäische Gerichtshof hat sie schließlich als Sozialbeitrag \
        eingestuft. Bescheiden gestartet, bringt sie heute mehr ein als die Einkommensteuer."),
    ("CSG_NON_DEDUCTIBLE",
        "Die Erhöhung um 1,7 Punkte im Jahr 2018, mit der die Abschaffung der Arbeitnehmerbeiträge zur \
        Kranken- und Arbeitslosenversicherung finanziert wurde, kam den Erwerbstätigen zugute, traf aber die \
        Rentner ohne Gegenleistung. Ihr Zorn nährte die Gelbwestenbewegung: Schon im Dezember 2018 führt \
        die Regierung einen Zwischensatz ein, um kleine Renten zu schonen."),
    ("CRDS",
        "Durch die Verordnung vom 24. Januar 1996 (Juppé-Plan) geschaffen, um die CADES zu speisen, die mit \
        der Tilgung der Sozialschuld beauftragte Kasse, sollte die CRDS 2009 auslaufen. Jede neue \
        Defizitwelle, zuletzt die Covid-Schulden, hat die Frist verschoben, derzeit auf 2033: Die \
        „vorübergehende“ Abgabe hat die Dreißig-Jahre-Marke überschritten."),
    ("CHOMAGE",
        "Die Unédic entsteht aus einem am 31. Dezember 1958 unterzeichneten Abkommen zwischen Arbeitgebern und \
        Gewerkschaften, auf Betreiben General de Gaulles, der ein paritätisches System einer staatlichen \
        Verwaltung vorzieht. André Bergeron, Chef von Force ouvrière, macht sie über Jahrzehnte zum Symbol \
        des Paritarismus. Seit 2018 hat sich das Gleichgewicht umgekehrt: Nach Abschaffung des \
        Arbeitnehmerbeitrags gibt der Staat den Verhandlungen per Rahmenschreiben den Rahmen vor und hat \
        per Dekret die Kontrolle übernommen, wenn sich die Sozialpartner nicht einigten."),
    ("AGIRC_ARRCO_T1",
        "Die leitenden Angestellten weigerten sich 1946-1947, im allgemeinen System aufzugehen: Der \
        Tarifvertrag vom 14. März 1947 gibt ihnen eine eigene Punktekasse, die AGIRC. Die übrigen \
        Arbeitnehmer erhalten das Gegenstück durch das Abkommen vom 8. Dezember 1961, das die ARRCO \
        begründet. Beide fusionieren am 1. Januar 2019 (Abkommen vom 30. Oktober 2015). Dasselbe Abkommen \
        hatte einen „Malus“ von 10 % für drei Jahre für alle eingeführt, die mit dem gesetzlichen Alter in \
        Rente gingen; sehr unbeliebt, wurde er 2023 abgeschafft."),
    ("AGIRC_ARRCO_T2",
        "Bis 2018 ließ sich der Status als leitender Angestellter direkt an der Rente ablesen: AGIRC-Beiträge, \
        garantierte Mindestpunktzahl, eigene Kasse. Die Fusion hat diese Unterscheidungsmerkmale \
        ausgelöscht, und selbst die Definition des cadre musste 2020 in einem branchenübergreifenden \
        Abkommen neu verhandelt werden."),
    ("AGIRC_ARRCO_CEG_T1",
        "Die CEG trat 2019 die Nachfolge der AGFF an, die ihrerseits 2001 aus einem bestimmten Grund \
        geschaffen worden war: Als 1982 die Rente mit 60 kam, zogen die Zusatzsysteme nicht mit. Es \
        brauchte eine eigene Struktur (die ASF 1983, dann die AGFF), um die Zahlung der Zusatzrenten \
        zwischen 60 und 65 ohne Abschlag zu finanzieren."),
    ("PREVOYANCE_CADRE_MIN",
        "Diese Pflicht von 1,50 % geht auf Artikel 7 des Tarifvertrags der leitenden Angestellten vom \
        14. März 1947 zurück: eine vom Arbeitgeber finanzierte Todesfallversicherung, Gegenleistung für die \
        Bindung der cadres an ihr eigenes System. Als die AGIRC 2019 verschwand, wäre die Pflicht beinahe \
        mit ihr verschwunden; das branchenübergreifende Abkommen vom 17. November 2017 hat sie erhalten."),
    ("REDUCTION_FILLON",
        "Die Beitragsentlastungen auf niedrige Löhne beginnen 1993 mit Édouard Balladur, werden mit dem \
        „Rabatt“ von Juppé ausgeweitet, dann mit den Hilfen zur 35-Stunden-Woche von Martine Aubry. Das \
        Gesetz vom 17. Januar 2003, getragen von Sozialminister François Fillon, fasst sie zu einer einzigen \
        Regelung zusammen: daher der Spitzname, der ihr geblieben ist. Ihre Kehrseite ist als \
        „Niedriglohnfalle“ bekannt: Jeder Euro Lohnerhöhung nahe dem Mindestlohn (SMIC) kostet den \
        Arbeitgeber einen Teil der Entlastung. Der Bericht Bozio-Wasmer (2024) hat das beziffert und die \
        Neuordnung von 2026 angeregt."),
    ("ALSACE_MOSELLE_MALADIE",
        "Als das Elsass und die Mosel von 1871 bis 1918 deutsch sind, erhalten sie die Sozialversicherungen \
        Bismarcks: Krankheit (1883), Unfall (1884), Alter (1889). Nach der Rückkehr zu Frankreich weigern \
        sich ihre Bewohner, Rechte aufzugeben, die weiter gingen als die des „inneren Frankreichs“; das \
        Gesetz vom 1. Juni 1924 erhält das Lokalrecht. Die ergänzende Krankenversicherung ist sein direkter \
        Erbe, ebenso wie die zwei zusätzlichen Feiertage (Karfreitag und 26. Dezember)."),
    ("AIDE_POSTE_EA",
        "Das Gesetz vom 10. Juli 1987 verpflichtet Unternehmen ab 20 Beschäftigten, mindestens 6 % \
        Menschen mit Behinderung zu beschäftigen, andernfalls ist eine Abgabe fällig. Das Gesetz vom \
        11. Februar 2005, das große Behindertengesetz, wandelt die früheren „geschützten Werkstätten“ in \
        entreprises adaptées um: Unternehmen des allgemeinen Arbeitsmarkts, dem Arbeitsrecht unterworfen, \
        und keine medizinisch-sozialen Einrichtungen mehr."),
    ("REDUC_SAL_HS",
        "„Mehr arbeiten, um mehr zu verdienen“: Der Wahlkampfslogan von Nicolas Sarkozy wird zum TEPA-Gesetz \
        vom August 2007, das Überstunden von Steuern und Beiträgen befreit. François Hollande schafft den \
        Großteil der Regelung 2012 ab; Emmanuel Macron führt sie wieder ein, unter dem Druck der Gelbwesten \
        auf den 1. Januar 2019 vorgezogen. Drei Kurswechsel in zwölf Jahren für dieselbe Zeile der \
        Lohnabrechnung."),
    ("DFP_HS",
        "Der pauschale Arbeitgeberabzug ist ein Überbleibsel des TEPA-Gesetzes von 2007: Als die Reform von \
        2012 die Befreiungen abschaffte, blieb er für Unternehmen mit weniger als 20 Beschäftigten erhalten. \
        Der Nachtragshaushalt vom Sommer 2022 hat ihn mit geringerem Betrag auf Unternehmen mit 20 bis 249 \
        Beschäftigten ausgeweitet."),
    ("FPT_CNRACL",
        "Die CNRACL wird durch die Verordnung vom 17. Mai 1945 geschaffen, neun Tage nach der \
        deutschen Kapitulation und fünf Monate vor den Oktober-Verordnungen zur Schaffung der \
        Sécurité sociale; sie wird weiterhin von der Caisse des dépôts verwaltet, von Bordeaux aus. \
        Lange Zeit dank einer günstigen Demografie im Überschuss, musste sie jahrzehntelang einen \
        Teil ihrer Einnahmen im Rahmen des „demografischen Ausgleichs“ (compensation démographique) \
        an andere Systeme abgeben. Die Alterung ihrer eigenen Mitglieder hat sie ins Defizit kippen \
        lassen, daher die Erhöhungen des Arbeitgebersatzes, die die Gebietskörperschaften und \
        Krankenhäuser tragen."),
    ("AGS",
        "Die AGS (Association pour la gestion du régime de garantie des créances des salariés) \
        entsteht durch das Gesetz vom 27. Dezember 1973, das wenige Monate nach der Lip-Affäre \
        verabschiedet wurde: Im Juni 1973 bringen in Besançon die Arbeiter des insolventen \
        Uhrenherstellers unter Führung des CFDT-Gewerkschafters Charles Piaget den Uhrenbestand am \
        12. Juni in Sicherheit und nehmen die Produktion am 18. unter dem Slogan „C'est possible : \
        on fabrique, on vend, on se paie“ wieder auf. Bis dahin lief der Arbeitnehmer eines \
        insolventen Unternehmens Gefahr, seine letzten Löhne nie zu erhalten. Das auf Vorschlag von \
        François Ceyrac, dem Präsidenten des CNPF, geschaffene System wird allein von den \
        Arbeitgebern finanziert und von den Arbeitgeberverbänden verwaltet: Es schießt bei \
        Sanierungs- und Liquidationsverfahren die unbezahlten Löhne vor und holt sich das Geld \
        anschließend als bevorrechtigter Gläubiger aus der Masse zurück."),
    ("APEC",
        "Die Association pour l'emploi des cadres wird am 27. Dezember 1966 von den Gewerkschaften \
        der leitenden Angestellten und den Arbeitgebern gegründet, die sie paritätisch verwalten. \
        Sie wird durch einen Beitrag allein auf die Gehälter der cadres finanziert, der zwischen \
        Arbeitgeber und Arbeitnehmer aufgeteilt wird, und begleitet leitende Angestellte und junge \
        Hochschulabsolventen bei der Stellensuche. Das nationale branchenübergreifende Abkommen vom \
        12. Juli 2011 legt ihren Status und ihre Aufgaben neu fest; im September 2011 kündigen FO, \
        die CFDT und die CGT an, es zu unterzeichnen, wobei die CFDT darin ein Mittel sieht, die \
        Aufspaltung der Apec in öffentlichen Dienst und kommerzielle Tätigkeiten zu verhindern."),
    ("CSA",
        "Die contribution solidarité autonomie ist ein Kind der Hitzewelle vom August 2003: 14 802 \
        zusätzliche Todesfälle vom 1. bis 20. August laut Inserm (Bericht von Denis Hémon und Éric \
        Jougla), vor allem ältere Menschen. Am 11. August antwortet Gesundheitsminister Jean- \
        François Mattei in der 20-Uhr-Sendung von TF1 im Polohemd, aus seinem Ferienhaus im Var. Die \
        Regierung von Jean-Pierre Raffarin antwortet mit dem Gesetz vom 30. Juni 2004: ein \
        „Solidaritätstag“, der ohne Bezahlung gearbeitet wird und dessen Gegenwert der Arbeitgeber \
        abführt, 0,3 % der Gehälter, an die Caisse nationale de solidarité pour l'autonomie, die \
        durch dasselbe Gesetz geschaffen wurde. Der erste gearbeitete Pfingstmontag, der 16. Mai \
        2005, wird zum Fiasko: Streikankündigungen in Serie, fast jeder zweite Schüler fehlt. Das \
        Gesetz Leonetti vom 16. April 2008 überlässt den Unternehmen die Wahl des Datums."),
    ("DIALOGUE_SOCIAL",
        "Der Arbeitgeberbeitrag zum sozialen Dialog (0,016 % der Gehälter) wird durch das Gesetz vom \
        5. März 2014 über die berufliche Bildung, die Beschäftigung und die soziale Demokratie \
        geschaffen, das von Arbeitsminister Michel Sapin getragen wurde. Er speist seit 2015 einen \
        paritätischen Fonds, den AGFPN, der das Geld nach ihrer Repräsentativität auf \
        Arbeitnehmergewerkschaften und Arbeitgeberorganisationen verteilt. Er folgt auf den Bericht \
        des Untersuchungsausschusses unter dem Vorsitz des Abgeordneten der Nouveau Centre Nicolas \
        Perruchot zur Finanzierung der Gewerkschaften, der am 30. November 2011 abgelehnt und damit \
        nicht veröffentlicht wurde, ein Novum seit 1958 für einen Untersuchungsausschuss, bevor Le \
        Point ihn im Februar 2012 vollständig veröffentlichte."),
    ("FNAL",
        "Der Fonds national d'aide au logement wird durch das Gesetz vom 16. Juli 1971 geschaffen, \
        das das soziale Wohngeld für ältere Menschen, Menschen mit Behinderung und junge \
        Arbeitnehmer einführt, die vom familienbezogenen Wohngeld des Gesetzes vom 1. September 1948 \
        vergessen worden waren. Die Arbeitgeber finanzieren ihn durch diesen Beitrag. Das Gesetz vom \
        3. Januar 1977, im Namen des Premierministers Raymond Barre von Jean-Pierre Fourcade \
        eingebracht, schafft die aide personnalisée au logement und verlagert die öffentliche \
        Anstrengung vom Bau auf die Haushalte. Am 22. Juli 2017 kündigt die Regierung von Édouard \
        Philippe eine Kürzung der APL um 5 Euro pro Monat zum 1. Oktober an, eine heftig umstrittene \
        Maßnahme zu Beginn der ersten Amtszeit von Emmanuel Macron."),
    ("FORFAIT_SOCIAL_PREV",
        "Der forfait social entsteht durch das Sozialversicherungsfinanzierungsgesetz für 2009, mit \
        einem Satz von 2 %, auf beitragsfreie Beträge: Gewinnbeteiligung (intéressement), \
        Beteiligung (participation), Mitarbeitersparen. Er steigt schnell: 4 % im Jahr 2010, 6 % im \
        Jahr 2011, 8 % im Jahr 2012, dem Jahr, in dem er auch die Arbeitgeberbeiträge zur Vorsorge \
        der Arbeitgeber mit mindestens 10 Beschäftigten aufnimmt, anstelle der früheren \
        Vorsorgesteuer. Am 1. August 2012 steigt er unter der Regierung von Jean-Marc Ayrault auf 20 \
        %, außer bei der Vorsorge, die bei 8 % bleibt. Zum 1. Januar 2019 schafft das \
        Sozialversicherungsfinanzierungsgesetz, das eine Maßnahme aus dem Gesetzentwurf Pacte von \
        Bruno Le Maire übernimmt, ihn auf die Gewinnbeteiligung der Unternehmen mit weniger als 250 \
        Beschäftigten ab."),
    ("FORMATION_PROF",
        "Die berufliche Weiterbildung entsteht durch das nationale branchenübergreifende Abkommen vom \
        9. Juli 1970, das insbesondere von François Ceyrac für den CNPF und von den fünf \
        Gewerkschaftsverbänden unterzeichnet wurde, und dann durch das Gesetz vom 16. Juli 1971, als \
        dessen Vater Jacques Delors gilt, damals Generalsekretär für die berufliche Bildung und die \
        soziale Förderung beim Premierminister Jacques Chaban-Delmas. Die Unternehmen müssen einen \
        Teil ihrer Lohnsumme für die Weiterbildung ihrer Beschäftigten aufwenden oder die Differenz \
        zahlen. Das compte personnel de formation ersetzt am 1. Januar 2015 das droit individuel à \
        la formation (Gesetz vom 5. März 2014); das Gesetz „Avenir professionnel“ vom 5. September \
        2018, getragen von Muriel Pénicaud, rechnet es in Euro um, und die Erhebung des Beitrags \
        geht im Januar 2022 auf die Urssaf über."),
    ("MUTUELLE",
        "Die betriebliche Zusatzkrankenversicherung für alle geht auf das nationale \
        branchenübergreifende Abkommen vom 11. Januar 2013 zurück, das durch das Gesetz vom 14. Juni \
        2013 zur Beschäftigungssicherung umgesetzt wurde: Seit dem 1. Januar 2016 muss jeder private \
        Arbeitgeber seine Beschäftigten absichern und mindestens die Hälfte des Beitrags \
        finanzieren. Am 13. Juni 2013 kippt der Conseil constitutionnel im Namen der \
        Vertragsfreiheit und der unternehmerischen Freiheit die Benennungsklauseln, mit denen eine \
        Branche einen einzigen Versicherer vorschreiben konnte. Die Mutuelles stammen von den \
        Hilfskassen auf Gegenseitigkeit (sociétés de secours mutuels) des 19. Jahrhunderts ab, für \
        die das Gesetz vom 1. April 1898, die sogenannte „Charta der Mutualité“, den Rahmen \
        festlegt."),
    ("PEEC",
        "Das „1 % logement“ entstand 1943 in Roubaix-Tourcoing: Textilindustrielle gründen auf \
        Initiative von Albert Prouvost das erste Comité interprofessionnel du logement und \
        finanzieren freiwillig den Wohnraum ihrer Arbeiter. Das Dekret vom 9. August 1953 macht die \
        Leistung für Unternehmen mit mindestens 10 Beschäftigten verpflichtend, in Höhe von 1 % der \
        Gehälter. Der Satz wird 1992 auf 0,45 % gesenkt, die Schwelle 2005 auf 20 Beschäftigte und \
        dann durch das Gesetz Pacte von 2019 auf 50 angehoben. Die Einsammelstellen sind seit dem 1. \
        Januar 2017 in einer einzigen Gruppe zusammengefasst, Action Logement."),
    ("PREVOYANCE_CONV",
        "Das Gesetz vom 31. Dezember 1989, nach Claude Évin, dem Minister für Solidarität, Gesundheit \
        und soziale Sicherung der Regierung von Michel Rocard, „loi Évin“ genannt, regelt die \
        kollektive Vorsorge: Der Versicherer eines verpflichtenden Kollektivvertrags darf einen \
        Arbeitnehmer nicht wegen seines Gesundheitszustands ablehnen, und der \
        Krankenversicherungsschutz wird für ehemalige Beschäftigte und Anspruchsberechtigte \
        verlängert. Die Portabilität der Leistungen nach Beendigung des Arbeitsvertrags geht auf \
        Artikel 14 des nationalen branchenübergreifenden Abkommens vom 11. Januar 2008 zurück, das \
        am 23. Juli 2008 für allgemeinverbindlich erklärt wurde, und wird dann durch das Gesetz vom \
        14. Juni 2013 verallgemeinert: zum 1. Juni 2014 für die Krankenversicherung, zum 1. Juni \
        2015 für die Vorsorge."),
    ("TAXE_APPRENTISSAGE",
        "Die Lehrlingssteuer (taxe d'apprentissage) wird durch das Finanzgesetz vom 13. Juli 1925 \
        geschaffen, sechs Jahre nach dem Gesetz Astier vom 25. Juli 1919 über den technischen \
        Unterricht, benannt nach Placide Astier, Abgeordneter und dann Senator der Ardèche, der am \
        6. März 1918 starb, bevor sein Text endgültig verabschiedet wurde. Das Gesetz „Avenir \
        professionnel“ vom 5. September 2018, getragen von Muriel Pénicaud, reformiert die Lehre; \
        seit 2022 wird die Steuer von der Urssaf erhoben, und der Arbeitgeber weist den Restbetrag \
        von 0,09 % weiterhin den Einrichtungen seiner Wahl auf der Plattform SOLTéA zu."),
    ("VERSEMENT_MOBILITE",
        "Der versement transport entsteht durch das Gesetz vom 12. Juli 1971 für die Region Paris und \
        wird dann mit dem Gesetz vom 11. Juli 1973 auf Ballungsräume mit mehr als 300 000 Einwohnern \
        ausgedehnt; die Schwelle sinkt 1974 auf 100 000 und dann mit dem Gesetz vom 4. August 1982 \
        auf 30 000. Die Arbeitgeber finanzieren damit den öffentlichen Nahverkehr, der ihre \
        Beschäftigten zur Arbeit bringt. Das Mobilitätsorientierungsgesetz (loi d'orientation des \
        mobilités) vom 24. Dezember 2019, das am 26. November 2018 von Élisabeth Borne, der für \
        Verkehr zuständigen Ministerin, im Ministerrat vorgestellt wurde, benennt ihn in „versement \
        mobilité“ um."),
    ("ESAT_AIDE_POSTE",
        "Die ESAT hießen früher centres d'aide par le travail (CAT), geregelt durch das Rahmengesetz \
        vom 30. Juni 1975 zugunsten von Menschen mit Behinderung, das von Simone Veil, der \
        Gesundheitsministerin, verteidigt und einstimmig verabschiedet wurde. Das Gesetz vom 11. \
        Februar 2005 für die Gleichberechtigung der Rechte und Chancen benennt sie um und führt die \
        garantierte Vergütung ein, die durch eine vom Staat gezahlte aide au poste ergänzt wird. Die \
        Beschäftigten der ESAT bleiben Nutzer ohne Arbeitsvertrag; das Gesetz für die \
        Vollbeschäftigung vom 18. Dezember 2023 eröffnet ihnen zum 1. Januar 2024 das \
        Gewerkschaftsrecht und das Streikrecht und zum 1. Juli 2024 eine Zusatzkrankenversicherung."),
    ("FPT_CNFPT",
        "Das Statut des territorialen öffentlichen Dienstes entsteht durch das Gesetz vom 26. Januar \
        1984, getragen von Anicet Le Pors, dem für den öffentlichen Dienst zuständigen \
        Staatssekretär, im Zuge der Dezentralisierungsgesetze von Gaston Defferre (Gesetz vom 2. \
        März 1982). Das Gesetz vom 12. Juli 1984 regelt die Fortbildung der \
        Gebietskörperschaftsbediensteten, finanziert durch einen Beitrag der Gebietskörperschaften \
        auf ihre Lohnsumme. Das Gesetz vom 13. Juli 1987, getragen von Yves Galland, dem für die \
        Gebietskörperschaften zuständigen beigeordneten Minister, überträgt diese Aufgabe einer \
        einzigen öffentlichen Einrichtung: dem Centre national de la fonction publique territoriale."),
    ("AGIRC_ARRCO_CET",
        "Die contribution d'équilibre technique entstand mit der Fusion von Agirc und Arrco zum 1. \
        Januar 2019, beschlossen durch das nationale branchenübergreifende Abkommen vom 30. Oktober \
        2015, während der Rechnungshof 2014 die Erschöpfung der Rücklagen der Agirc, des Systems der \
        cadres, bereits für 2018 vorhersagte. Sie folgt auf die „contribution exceptionnelle et \
        temporaire“, die durch die Agirc-Abkommen vom 25. April 1996 eingeführt und zum 1. Januar \
        1997 angewendet wurde: Das Kürzel CET hat die Fusion überlebt, wobei aus „temporaire“ \
        „d'équilibre technique“ wurde."),

    // ──────────────────────────────── Suisse ───────────────────────────────
    ("CH_AVS",
        "Die AHV gehörte schon zu den Forderungen des Landesstreiks vom November 1918. Ein Verfassungsartikel \
        wird 1925 angenommen, doch das erste Gesetz 1931 abgelehnt. Erst die Volksabstimmung vom 6. Juli \
        1947 bringt den Durchbruch: rund 80 % Ja bei Rekordbeteiligung. In jüngerer Zeit hat das Volk das \
        Rentenalter der Frauen auf 65 Jahre erhöht (AHV 21, September 2022, mit knapper Mehrheit) und im \
        März 2024 eine 13. Rente angenommen, die erste linke Initiative zu den Sozialversicherungen, die \
        die Hürde nahm."),
    ("CH_AI",
        "Bereits 1925 zusammen mit der AHV in der Verfassung verankert, tritt die Invalidenversicherung erst \
        1960 in Kraft. Angesichts der stark steigenden Zahl der Renten hat die 5. Revision (2008) den \
        Grundsatz „Eingliederung vor Rente“ aufgestellt: Die IV finanziert zuerst die Rückkehr in die \
        Arbeit."),
    ("CH_APG",
        "Die EO entstand 1940, um den Lohnausfall mobilisierter Soldaten auszugleichen. Dieses System diente \
        als Vehikel für die Mutterschaftsversicherung, die das Volk mehrmals ablehnte (1984, 1987, 1999), \
        bevor sie im September 2004 angenommen wurde. Der zweiwöchige Vaterschaftsurlaub ging denselben \
        Weg, in der Abstimmung vom September 2020 gutgeheißen."),
    ("CH_AC",
        "Bis Mitte der 1970er-Jahre war die Arbeitslosenversicherung in der Schweiz freiwillig. Der Ölschock \
        und die folgende Entlassungswelle führten zum Obligatorium: Verfassungsartikel von 1976, Gesetz \
        (AVIG) von 1982."),
    ("CH_LPP",
        "Das „Drei-Säulen“-System wurde mit der Abstimmung vom Dezember 1972 in der Verfassung verankert, \
        vorgezogen einer Initiative der Partei der Arbeit, die eine einzige, großzügige Volkspension \
        wollte. Danach dauerte es mehr als zehn Jahre, bis das BVG 1985 in Kraft trat."),
    ("CH_AAP",
        "Das Gesetz über die Kranken- und Unfallversicherung wird im Februar 1912 in der Volksabstimmung \
        angenommen. Es schafft die SUVA, eine öffentliche Anstalt mit Sitz in Luzern, die seit 1918 die \
        Unfälle in der Industrie und in risikoreichen Berufen versichert."),
    ("CH_AANP",
        "Eine Schweizer Besonderheit: Der Unfall außerhalb der Arbeit, beim Skifahren oder Heimwerken, ist \
        durch die Versicherung des Arbeitnehmers gedeckt. Aus dem Gesetz von 1911 und der SUVA \
        hervorgegangen, wurde diese Deckung durch das Unfallversicherungsgesetz von 1981 auf alle Branchen \
        ausgedehnt."),
    ("CH_IS",
        "In Genf steht die Quellensteuer der französischen Grenzgänger im Mittelpunkt eines Abkommens vom \
        29. Januar 1973: Der Kanton besteuert die Löhne vor Ort und zahlt den Departements Ain und \
        Haute-Savoie eine Ausgleichszahlung, berechnet auf der Lohnsumme der Grenzgänger. Acht weitere \
        Kantone fallen unter ein Abkommen von 1983, nach dem der Grenzgänger in Frankreich besteuert wird."),

    // ────────────────────────────── Luxembourg ─────────────────────────────
    ("LU_AM",
        "Luxemburg führt bereits 1901 nach dem Vorbild Bismarcks die Pflichtkrankenversicherung der Arbeiter \
        ein. Über ein Jahrhundert lang gehören Arbeiter und Privatbeamte verschiedenen Kassen an; das \
        „Einheitsstatut“ vom 1. Januar 2009 vereint sie in einer einzigen Nationalen Gesundheitskasse."),
    ("LU_ME",
        "Die Mutualité des employeurs entstand mit dem Einheitsstatut von 2009: Durch die Abschaffung der \
        Unterscheidung zwischen Arbeitern und Angestellten verallgemeinerte die Reform die Lohnfortzahlung \
        im Krankheitsfall. Damit kleine Unternehmen die Kosten nicht allein tragen, teilen die Arbeitgeber \
        sie untereinander."),
    ("LU_AP",
        "Wie seine Nachbarn hat Luxemburg seine Renten schon zu Beginn des 20. Jahrhunderts nach deutschem \
        Vorbild aufgebaut. Das Land hat lange eine beträchtliche Reserve angesammelt, verwaltet von einem \
        Ausgleichsfonds, dank des hohen Anteils von Grenzgängern, die Beiträge zahlen, ohne schon Rente zu \
        beziehen."),

    // ────────────────────────────── Allemagne ──────────────────────────────
    ("DE_KRANKENVERSICHERUNG",
        "Das Gesetz von 1883 über die Krankenversicherung der Arbeiter ist die erste der \
        Sozialversicherungen Bismarcks. Der Kanzler kündigt sie in der Kaiserlichen Botschaft vom \
        17. November 1881 an; das Kalkül ist politisch: Nachdem er die sozialistischen Organisationen \
        verboten hat (Gesetz von 1878), will er die Arbeiter von der Sozialdemokratie lösen, indem er ihnen \
        einen Schutz durch den Staat anbietet."),
    ("DE_UNFALLVERSICHERUNG",
        "Die Unfallversicherung, zweite Säule Bismarcks, stammt von 1884. Die Berufsgenossenschaften, nach \
        Branchen gegliederte Zusammenschlüsse der Arbeitgeber, die sie bis heute tragen, sind fast so alt \
        wie das System selbst."),
    ("DE_RENTENVERSICHERUNG",
        "Die Invaliditäts- und Altersversicherung von 1889 setzte das Rentenalter auf 70 Jahre fest. Die \
        große Reform von 1957 unter Adenauer koppelt die Renten an die Löhne. 1986 klebt Arbeitsminister \
        Norbert Blüm Plakate mit „Die Rente ist sicher“; der Satz ist in Deutschland zum Paradebeispiel \
        des belächelten politischen Versprechens geworden."),
    ("DE_ARBEITSLOSENVERSICHERUNG",
        "Die deutsche Arbeitslosenversicherung entsteht 1927 in der Weimarer Republik. Drei Jahre später \
        bringt ein Streit über ihre Finanzierung im März 1930 die letzte große Koalition von Weimar zu Fall: \
        ein Zwist um wenige Zehntelpunkte Beitrag, an der Schwelle der Krise, die die Republik hinwegfegen \
        wird."),
    ("DE_PFLEGEVERSICHERUNG",
        "Die Pflegeversicherung, fünfte Säule der Sozialversicherung, wird 1995 von Norbert Blüm geschaffen. \
        Um die Kosten der Arbeitgeber auszugleichen, wird ein Feiertag gestrichen: der Buß- und Bettag. Nur \
        Sachsen hat ihn behalten, und seine Arbeitnehmer zahlen dafür einen höheren Anteil am Beitrag. Der \
        Zuschlag für Kinderlose geht auf ein Urteil des Bundesverfassungsgerichts von 2001 zurück."),
    ("DE_LOHNSTEUER",
        "Der Einbehalt der Lohnsteuer durch den Arbeitgeber geht auf die Finanzreform von Matthias Erzberger \
        1920 zurück, die die Einkommensteuer auf Reichsebene zentralisiert. Erzberger, von der \
        nationalistischen Rechten schon verhasst, weil er den Waffenstillstand von 1918 unterzeichnet \
        hatte, wird 1921 ermordet."),
    ("DE_SOLI",
        "1991 unter Kanzler Kohl zur Finanzierung der Wiedervereinigung eingeführt, sollte der Soli \
        vorübergehend sein. 2021 für rund 90 % der Steuerzahler abgeschafft, besteht er für die höchsten \
        Einkommen fort; das Bundesverfassungsgericht hat im März 2025 entschieden, dass diese Beibehaltung \
        mit dem Grundgesetz vereinbar bleibt."),
    ("DE_KIRCHENSTEUER",
        "Die Kirchensteuer ist das historische Gegenstück zu den Säkularisationen von 1803, als die \
        Kirchengüter an die Fürsten übergingen. Die Weimarer Verfassung (1919) garantiert sie, und das \
        Grundgesetz von 1949 hat den Artikel übernommen. Der Staat zieht sie mit der Lohnsteuer ein; man \
        entgeht ihr durch den offiziellen Kirchenaustritt, den Hunderttausende Deutsche jedes Jahr \
        vollziehen."),

    // ──────────────────────────────── Autriche ─────────────────────────────
    ("AT_SV",
        "Österreich-Ungarn führt im Gefolge Deutschlands die Unfallversicherung (1887) und die \
        Krankenversicherung (1888) ein. Das geltende Recht beruht auf dem ASVG, dem Allgemeinen \
        Sozialversicherungsgesetz von 1955, dem Jahr, in dem das Land seine volle Souveränität \
        wiedererlangt."),
    ("AT_LOHNSTEUER",
        "Eine österreichische Besonderheit: Das 13. und 14. Monatsgehalt, im Sommer und zum Jahresende \
        ausgezahlt, werden mit einem ermäßigten Pauschalsteuersatz besteuert. Dieser seit Langem in den \
        Kollektivverträgen verankerte Vorteil gehört zu den am stärksten verteidigten Errungenschaften des \
        Landes."),

    // ───────────────────────────────── Italie ──────────────────────────────
    ("IT_IVS",
        "Der Vorläufer der INPS ist eine 1898 gegründete nationale Vorsorgekasse mit freiwilliger \
        Mitgliedschaft. Die Dini-Reform von 1995 stellt Italien auf eine „beitragsbezogene“ Berechnung um, \
        die auf den gezahlten Beiträgen beruht. Im Dezember 2011, mitten in der Schuldenkrise, verkündet \
        Ministerin Elsa Fornero die Anhebung des Rentenalters und das Einfrieren der Rentenanpassung und \
        bricht mitten in der Pressekonferenz in Tränen aus: Das Bild ging durch das ganze Land."),
    ("IT_TFR",
        "Der TFR ersetzte 1982 die frühere Dienstalterabfindung. Dieser vom Arbeitgeber zurückgestellte \
        aufgeschobene Lohn diente italienischen Unternehmen lange als billige Finanzierung. Seit 2007 wird \
        der TFR von Arbeitnehmern, die nichts sagen, in einen Pensionsfonds gelenkt („Schweigen gilt als \
        Zustimmung“); viele haben sich entschieden, ihn im Unternehmen zu lassen."),
    ("IT_IRPEF",
        "Die IRPEF entsteht aus der großen Steuerreform von 1973-1974. Bei ihrer Einführung hatte sie 32 \
        Stufen, von 10 % bis 72 %. Die aufeinanderfolgenden Reformen haben nur noch wenige übrig gelassen; \
        die Zahl der Stufen zu verringern oder gar eine „Flat Tax“ einzuführen, ist zu einem politischen \
        Markenzeichen der italienischen Rechten geworden."),
    ("IT_ADD_REG",
        "Der regionale Zuschlag wird 1997 zusammen mit der IRAP von Finanzminister Vincenzo Visco im Rahmen \
        des „Steuerföderalismus“ eingeführt: Die Regionen finanzieren ihr Gesundheitswesen durch eine \
        Steuer, deren Satz sie selbst festlegen. Folglich wird dasselbe Gehalt in Mailand und in Neapel \
        nicht gleich besteuert."),
    ("IT_INAIL",
        "Das Gesetz vom 17. März 1898 macht die Unfallversicherung der Industriearbeiter zur Pflicht, im \
        selben Jahr wie das französische Gesetz. Die INAIL, ein einheitliches Institut, wird 1933 \
        gegründet."),
    ("IT_NASPI",
        "Die NASpI ist ein Baustein des Jobs Act von Matteo Renzi (2015), der auch den Kündigungsschutz \
        nach dem berühmten Artikel 18 des Arbeiterstatuts von 1970 lockerte, um den Preis eines dauerhaften \
        Bruchs mit der Gewerkschaft CGIL."),
    ("IT_MATERNITA",
        "Das Gesetz 1204 von 1971 zum Schutz berufstätiger Mütter war eine der großen Errungenschaften der \
        Jahre sozialer Mobilisierung nach dem „heißen Herbst“ 1969. Der verpflichtende Vaterschaftsurlaub \
        erschien erst 2012, für einen einzigen Tag."),
    ("IT_BONUS_CUNEO",
        "Der „cuneo fiscale“, der Abstand zwischen dem, was ein Arbeitnehmer kostet, und dem, was er \
        ausgezahlt bekommt, ist eine italienische Obsession. Der „80-Euro-Bonus“ von Matteo Renzi (2014) \
        eröffnete eine Reihe von Regelungen, die jede Regierung umbenannt und verlängert hat: Draghi, dann \
        Meloni haben ihn ausgeweitet und seine Form geändert."),
    ("IT_ESONERO",
        "Die Befreiung von Arbeitnehmerbeiträgen wurde 2022 von der Regierung Draghi gegen die Inflation \
        eingeführt und dann von der Regierung Meloni ausgeweitet. Von Jahr zu Jahr verlängert, wurde sie ab \
        2025 in einen Steuervorteil umgewandelt."),
    ("IT_FONDO_GARANZIA",
        "Der Garantiefonds für den TFR wurde durch dasselbe Gesetz von 1982 geschaffen wie der TFR selbst: \
        Ohne ihn konnte ein über Jahre aufgeschobener Lohn mit der Insolvenz des Arbeitgebers \
        verschwinden."),

    // ──────────────────────────────── Espagne ──────────────────────────────
    ("ES_CC",
        "Das erste spanische Sozialgesetz ist das Dato-Gesetz von 1900 über Arbeitsunfälle. Das Nationale \
        Vorsorgeinstitut wird 1908 gegründet; doch die moderne Sozialversicherung entsteht erst mit dem \
        Grundlagengesetz von 1963, 1967 unter dem Franquismus in Kraft getreten. 1995 verpflichtet der \
        „Pakt von Toledo“ alle Parteien, die Renten aus dem Wahlkampf herauszuhalten."),
    ("ES_MEI",
        "Der Mechanismus der Generationengerechtigkeit ist das Werk von Minister José Luis Escrivá \
        (2021-2023). Er ersetzt den „Nachhaltigkeitsfaktor“ der Rajoy-Reform von 2013, der die Renten mit \
        steigender Lebenserwartung gesenkt hätte und nie angewendet wurde."),
    ("ES_FOGASA",
        "Der FOGASA wird 1976, während des Übergangs zur Demokratie, geschaffen, um den Arbeitnehmern bei \
        Zahlungsunfähigkeit des Arbeitgebers die Zahlung ihrer Löhne zu garantieren."),
    ("ES_DESEMPLEO",
        "Die Arbeitsmarktreform von 2021, von Ministerin Yolanda Díaz mit Gewerkschaften und Arbeitgebern \
        ausgehandelt, machte den unbefristeten Vertrag zur Regel, in einem Land, das lange Europameister \
        bei befristeten Verträgen war. Höhere Arbeitslosenbeiträge auf befristete Verträge sind eines \
        ihrer Instrumente."),

    // ──────────────────────────────── Portugal ─────────────────────────────
    ("PT_SS",
        "Unter dem Estado Novo Salazars ist die Vorsorge in berufsständischen Kassen organisiert (Gesetz von \
        1935). Nach der Nelkenrevolution vom 25. April 1974 werden diese Kassen zu einer universellen \
        Sozialversicherung vereinigt, die die Verfassung von 1976 verankert."),
    ("PT_IRS",
        "Die IRS trat am 1. Januar 1989 in Kraft und ersetzte ein Flickwerk von Schedulensteuern. Portugal \
        hat seitdem Sonderregelungen vervielfacht, wie die für „nicht gewöhnlich Ansässige“ (2009), die \
        ausländische Rentner und Führungskräfte anzog, bevor sie 2024 für Neuankömmlinge geschlossen \
        wurde."),
    ("PT_FCT",
        "Der Arbeitsausgleichsfonds und sein Garantiefonds wurden 2013 im Rahmen des Hilfsprogramms der \
        „Troika“ (IWF, EZB, Europäische Kommission) geschaffen, als Gegenstück zur Senkung der \
        Abfindungen."),

    // ──────────────────────────────── Belgique ─────────────────────────────
    ("BE_ONSS_SAL",
        "Die belgische Sozialversicherung entsteht aus einem „Sozialpakt“, der während der Besatzung im \
        Geheimen zwischen Arbeitgebern und Gewerkschaftern ausgehandelt wurde. Der Gesetzeserlass vom \
        28. Dezember 1944 schafft das LSS (ONSS), das seitdem alle Beiträge an einer Stelle erhebt."),
    ("BE_ONSS_PAT",
        "Die belgische Sozialkonzertierung beruht seit 1944 auf der Idee, dass Arbeitgeber und \
        Gewerkschaften die Sozialversicherung gemeinsam verwalten. Die automatische Lohnindexierung, in \
        Europa selten, ist ein weiterer Pfeiler: Die Arbeitgeber stellen sie im Namen der \
        Wettbewerbsfähigkeit regelmäßig infrage."),
    ("BE_PP",
        "Die Steuerreform von 1962 führt die Steuer der natürlichen Personen und den vom Arbeitgeber \
        einbehaltenen Berufssteuervorabzug ein. Belgien gehört seit Langem zu den OECD-Ländern, in denen \
        Arbeit am stärksten besteuert wird: Jede Regierung kündigt einen „Tax Shift“ an, um das zu \
        korrigieren."),
    ("BE_BONUS_EMPLOI",
        "Der Beschäftigungsbonus, 2005 geschaffen, antwortet auf ein bestimmtes Problem: Bei niedrigem Lohn \
        war der Nettogewinn, eine Arbeit aufzunehmen, statt eine Leistung zu beziehen, manchmal fast null. \
        Man nennt das die „Beschäftigungsfalle“."),
    ("BE_RED_STRUCT",
        "Die strukturelle Ermäßigung entstand 2004 aus der Zusammenlegung mehrerer Entlastungen der \
        Arbeitgeberbeiträge. Sie ist das belgische Gegenstück zur französischen Fillon-Ermäßigung, mit \
        derselben degressiven Logik."),

    // ──────────────────────────────── Royaume-Uni ──────────────────────────
    ("UK_NI_SAL",
        "Die National Insurance entsteht durch den National Insurance Act von 1911, getragen von David Lloyd \
        George: Er verkauft die Reform mit einem berühmt gewordenen Slogan, „ninepence for fourpence“ (neun \
        Pence Leistungen für vier Pence Beitrag). Der Beveridge-Bericht von 1942 und das Gesetz der \
        Regierung Attlee von 1946 machen sie zum Fundament des britischen Wohlfahrtsstaats."),
    ("UK_NI_PAT",
        "Die Erhöhung der Arbeitgeber-National-Insurance auf 15 % ab April 2025, angekündigt im ersten \
        Haushalt von Rachel Reeves, der ersten Schatzkanzlerin, war die von britischen Unternehmen am \
        heftigsten kritisierte Maßnahme dieses Haushalts."),
    ("UK_INCOME_TAX",
        "Die britische Einkommensteuer wurde 1799 von William Pitt dem Jüngeren erfunden, um den Krieg gegen \
        das revolutionäre Frankreich zu finanzieren. 1816 abgeschafft, 1842 von Robert Peel \
        wiedereingeführt, sollte sie stets vorübergehend sein. Der Quellenabzug, PAYE, wird 1944 \
        eingeführt."),

    // ──────────────────────────────── Irlande ──────────────────────────────
    ("IE_USC",
        "Die Universal Social Charge wurde mit dem Haushalt 2011 eingeführt, auf dem Höhepunkt der irischen \
        Bankenkrise und des europäischen Rettungsplans, als Ersatz für zwei frühere Abgaben. Als \
        Notmaßnahme gedacht, ist sie geblieben."),
    ("IE_PRSI",
        "Die heutige PRSI stammt von 1979. Die schrittweise Anhebung ihrer Sätze, ab 2024 beschlossen, \
        finanziert die Renten angesichts der Alterung der Bevölkerung, nachdem das Vorhaben, das \
        Rentenalter auf 67 Jahre anzuheben, unter dem Druck der Bevölkerung aufgegeben worden war."),

    // ──────────────────────────────── Pays-Bas ─────────────────────────────
    ("NL_LOONHEFFING",
        "Die AOW-Grundrente, deren Beiträge in der loonheffing enthalten sind, wurde 1957 von \
        Ministerpräsident Willem Drees eingeführt. Generationen von Rentnern sagten „trekken van Drees“ \
        („von Drees beziehen“), wenn sie von ihrer Rente sprachen."),
    ("NL_ZVW",
        "Das Krankenversicherungsgesetz von 2006, getragen von Minister Hans Hoogervorst, hob die \
        Unterscheidung zwischen öffentlichen Kassen und privater Versicherung auf: Alle Einwohner schließen \
        eine Basisversicherung bei konkurrierenden privaten Versicherern ab, ein in Europa einzigartiges \
        Modell."),
    ("NL_AOF",
        "Das alte Invaliditätsgesetz, die WAO von 1967, wurde Opfer seines Erfolgs: Anfang der 1990er-Jahre \
        bezogen fast eine Million Niederländer Leistungen daraus, und Ministerpräsident Ruud Lubbers sprach \
        von einem „kranken“ Land. Die WIA ersetzte sie 2006 und legt den Schwerpunkt auf die verbleibende \
        Arbeitsfähigkeit."),

    // ─────────────────────────────── Scandinavie ───────────────────────────
    ("SE_SKATT",
        "1976 entdeckt Astrid Lindgren, die Schöpferin von Pippi Langstrumpf, dass die Steuerregeln sie zu \
        einem Grenzsteuersatz von über 100 % führen. Sie veröffentlicht ein satirisches Märchen, \
        „Pomperipossa in Monismanien“. Die Debatte, die es auslöst, trägt im selben Jahr zur Niederlage der \
        Sozialdemokraten bei, die seit 44 Jahren an der Macht waren."),
    ("SE_ARBETSGIVARAVGIFT",
        "Die Rentenreform von 1994-1999, von fünf Parteien beschlossen, schuf ein System fiktiver Konten, das \
        in mehreren Ländern nachgeahmt wurde. Jedes Jahr erhalten die Schweden einen orangefarbenen \
        Umschlag mit einer Übersicht ihrer Ansprüche: „orange kuvertet“ ist zu einem nationalen Symbol \
        geworden."),
    ("DK_AM",
        "Der arbejdsmarkedsbidrag (Arbeitsmarktbeitrag) wurde 1994 durch die Steuerreform der \
        sozialdemokratischen Regierung von Poul Nyrup Rasmussen geschaffen. Dänemark finanziert den \
        Großteil seines Sozialschutzes über Steuern statt über Beiträge, was eine der höchsten \
        Einkommensbelastungen der Welt erklärt."),
    ("DK_ATP",
        "Die ATP, eine verpflichtende Zusatzrente, wurde 1964 eingeführt. Ihr pauschaler, nicht \
        lohnabhängiger Beitrag macht sie zu einer Kuriosität unter den europäischen Rentensystemen."),
    ("FI_TYEL",
        "Finnland führte 1962 die Rente der Beschäftigten der Privatwirtschaft ein, verwaltet von privaten \
        Versicherungsgesellschaften mit öffentlichem Auftrag, ein originelles Modell dezentraler Verwaltung \
        eines Pflichtsystems."),

    // ──────────────────────────────── Pays baltes ──────────────────────────
    ("EE_TULUMAKS",
        "1994 wird Estland unter dem jungen Ministerpräsidenten Mart Laar eines der ersten Länder Europas mit \
        einer Einkommensteuer zum Einheitssatz. Das Beispiel inspirierte in den 2000er-Jahren ganz Mittel- \
        und Osteuropa."),
    ("EE_KOGUMISPENSION",
        "Seit 2002 für die jüngeren Jahrgänge verpflichtend, wurde die zweite Säule 2021 auf Initiative der \
        Partei Isamaa freiwillig. Zehntausende Esten sind ausgetreten, um ihr Erspartes zurückzubekommen."),
    ("EE_SOTSIAALMAKS",
        "Die estnische Sozialsteuer von 33 % wird vollständig vom Arbeitgeber gezahlt und finanziert zugleich \
        Rente und Gesundheit. Das Land hat sich für eine einzige, übersichtliche Abgabe statt einer Reihe \
        von Beiträgen entschieden."),
    ("LT_SODRA",
        "2019 hat Litauen fast alle Arbeitgeberbeiträge auf den Arbeitnehmer übertragen und zum Ausgleich \
        die Bruttolöhne um fast 29 % angehoben: Der Nettolohn änderte sich nicht, aber die Abrechnung machte \
        die tatsächlichen Kosten des Sozialschutzes sichtbar."),
    ("LV_IIN",
        "Lettland hat 2018 seine Einheitssteuer zugunsten eines progressiven Tarifs aufgegeben, entgegen dem \
        Trend, der die Region seit den 1990er-Jahren geprägt hatte."),

    // ──────────────────────────── Europe centrale ──────────────────────────
    ("PL_EMERYTALNE",
        "Die Reform von 1999 schuf verpflichtende private Pensionsfonds, die OFE. 2014 überträgt die \
        Regierung von Donald Tusk etwa die Hälfte ihres Vermögens an die staatliche Versicherung ZUS, um die \
        Staatsschuld zu senken: eine der spektakulärsten Kehrtwenden bei der kapitalgedeckten \
        Altersvorsorge in Europa."),
    ("PL_ZDROWOTNE",
        "Der „Polski Ład“ (Polnische Ordnung), die Steuerreform der PiS-Regierung von 2022, hob die \
        steuerliche Absetzbarkeit des Gesundheitsbeitrags auf. Ihr chaotisches Inkrafttreten zwang zu \
        eiligen Korrekturen der Abrechnungen vom Januar 2022, auf denen manche Nettolöhne gesunken waren."),
    ("CZ_DAN",
        "Bis 2020 wurde die tschechische Steuer auf einen „Superbruttolohn“ berechnet, der dem Bruttolohn die \
        Arbeitgeberbeiträge hinzurechnete. Diese 2008 eingeführte Kuriosität wurde 2021 abgeschafft."),
    ("SK_DAN",
        "2004 führt die Slowakei unter Ivan Mikloš einen Einheitssatz von 19 % auf Einkommen, Unternehmen und \
        Mehrwertsteuer ein und wird zum europäischen Schaufenster der „Flat Tax“. Die Regierung Fico führt \
        2013 wieder eine Stufe von 25 % ein."),
    ("HU_SZJA",
        "Das Ungarn Viktor Orbáns führte 2011 eine Einkommensteuer mit Einheitssatz von 16 % ein, 2016 auf \
        15 % gesenkt. Der Bevölkerungspolitik entsprechend sind Mütter von vier Kindern seit 2020 befreit; \
        unter 25-Jährige seit 2022, bis zu einer bestimmten Grenze."),
    ("HU_SZOCHO",
        "Der ungarische Arbeitgeber-Sozialbeitrag wurde Schritt für Schritt gesenkt, von 27 % im Jahr 2016 \
        auf 13 % im Jahr 2022, im Rahmen von Lohnvereinbarungen mit den Sozialpartnern: niedrigere Abgaben \
        gegen einen höheren Mindestlohn."),
    ("RO_CAS",
        "2018 hat Rumänien fast alle Sozialbeiträge vom Arbeitgeber auf den Arbeitnehmer verlagert und \
        verlangt, dass die Bruttolöhne entsprechend angehoben werden. Die als „Steuerrevolution“ \
        bezeichnete Maßnahme erklärt, warum der rumänische Arbeitnehmer den Großteil der Beiträge auf \
        seiner Abrechnung trägt."),
    ("RO_IMPOZIT",
        "Rumänien führte 2005 eine Einheitssteuer ein (16 %) und senkte sie 2018 auf 10 %, einen der \
        niedrigsten Sätze der Europäischen Union."),
    ("BG_DANAK",
        "Mit seiner 2008 eingeführten Einheitssteuer von 10 % hat Bulgarien eine der niedrigsten \
        Einkommensteuern der Europäischen Union. Am 1. Januar 2026 hat es den Euro eingeführt, wodurch alle \
        Beitragsbemessungsgrenzen umgerechnet werden mussten."),
    ("HR_POREZ",
        "Die Steuerreform von 2024 schaffte den „prirez“ ab, einen kommunalen Zuschlag zur Einkommensteuer, \
        und überließ es den Städten, ihre Einkommensteuersätze innerhalb eines gesetzlichen Rahmens selbst \
        festzulegen."),
    ("GR_EFKA",
        "Die EFKA wurde 2017 geschaffen, um eine Vielzahl berufsständischer Kassen zu vereinen, darunter die \
        IKA der Beschäftigten der Privatwirtschaft. Während der Staatsschuldenkrise wurden die griechischen \
        Renten in Umsetzung der mit den Gläubigern unterzeichneten Memoranden mehrfach gekürzt."),
    ("CY_GESY",
        "Zypern verfügt erst seit 2019 über ein universelles Gesundheitssystem, mit dem Start des GESY, das \
        seit einem Gesetz von 2001 erwartet wurde. Bis dahin wurde ein großer Teil der Versorgung direkt \
        bezahlt oder über private Versicherungen abgedeckt."),

    // ───────────────────────────── Micro-États ─────────────────────────────
    ("AD_IRPF",
        "Andorra kannte bis 2015 keine Einkommensteuer für natürliche Personen. Ihre Einführung mit einem \
        Höchstsatz von 10 % gehört zu den Verpflichtungen, die das Fürstentum einging, um von den Listen \
        der Steueroasen zu kommen und mit der Europäischen Union zu verhandeln."),
    ("MC_CAR",
        "Monaco erhebt keine Einkommensteuer, seit Fürst Karl III. sie 1869 dank der Einnahmen des Casinos \
        abgeschafft hat. Nur die Franzosen entgehen ihr nicht: Nach der Krise von 1962, in der General de \
        Gaulle Zollkontrollen an der Grenze einrichten ließ, unterwirft sie das Steuerabkommen von 1963 der \
        französischen Steuer."),

    // ──────────────────────────────── Amérique du Nord ─────────────────────
    ("US_SS",
        "Der Social Security Act wird am 14. August 1935 von Franklin D. Roosevelt unterzeichnet, mitten in \
        der Großen Depression. Die erste Rentenempfängerin, Ida May Fuller, Lehrerin aus Vermont, hatte \
        weniger als 25 Dollar eingezahlt; sie wurde 100 Jahre alt und bezog fast 23.000 Dollar Rente."),
    ("US_MEDICARE",
        "Medicare wird 1965 von Lyndon B. Johnson im Rahmen der „Great Society“ geschaffen. Er unterzeichnet \
        das Gesetz in Independence (Missouri), im Beisein des früheren Präsidenten Harry Truman, dessen \
        Krankenversicherungsprojekt gescheitert war: Truman erhält die erste Medicare-Karte."),
    ("US_ADD_MEDICARE",
        "Der Zuschlag von 0,9 % auf hohe Einkommen wurde 2013 durch den Affordable Care Act, „Obamacare“, \
        eingeführt, um die Reform der Krankenversicherung zu finanzieren."),
    ("US_FUTA",
        "Die bundesweite Arbeitslosenversicherung ist Teil des Social Security Act von 1935. Ihr \
        Anrechnungsmechanismus, der einen Satz von 6 % für Arbeitgeber, die in ein bundesstaatliches System \
        einzahlen, auf 0,6 % senkt, sollte jeden Bundesstaat dazu bringen, eine eigene \
        Arbeitslosenversicherung zu schaffen."),
    ("US_IMPOT_FED",
        "Die Bundeseinkommensteuer wurde erst durch den 16. Zusatzartikel von 1913 möglich, nachdem der \
        Oberste Gerichtshof sie 1895 für verfassungswidrig erklärt hatte. Der Quellenabzug wird 1943 zur \
        Kriegsfinanzierung eingeführt, auf eine Idee des Ökonomen Beardsley Ruml."),
    ("US_IMPOT_STATE",
        "Der kalifornische Zuschlag von 1 % auf Einkommen über einer Million Dollar wurde durch Proposition 63 \
        geschaffen, 2004 per Referendum angenommen, um psychiatrische Versorgung zu finanzieren. \
        Kalifornien hat damit den höchsten Grenzsteuersatz aller US-Bundesstaaten."),
    ("US_CA_SDI",
        "Kalifornien war 2004 der erste US-Bundesstaat, der eine bezahlte Familienfreistellung einführte, \
        finanziert durch diesen Beitrag. Die USA bleiben das einzige reiche Land ohne bezahlten \
        Mutterschaftsurlaub auf Bundesebene."),
    ("CA_RPC2",
        "Der Ausbau des Canada Pension Plan wurde 2016 zwischen Ottawa und den Provinzen vereinbart, die \
        erste große Erweiterung seit seiner Gründung; er wird ab 2019 schrittweise umgesetzt, und Québec \
        hat sein eigenes System nach demselben Zeitplan ausgebaut."),
    ("ON_IMPOT_PROV",
        "Anders als Québec überlässt Ontario die Erhebung seiner Einkommensteuer der Canada Revenue Agency, \
        auf Grundlage eines Steuererhebungsabkommens: Der Arbeitnehmer in Ontario reicht eine einzige \
        Erklärung ein."),
    ("CA_RPC",
        "Der Canada Pension Plan wird 1965 unter der Regierung von Lester B. Pearson geschaffen. Das Québec \
        Jean Lesages lehnt den Beitritt ab und schafft ein eigenes System; die Reserven Québecs speisen die \
        Caisse de dépôt et placement du Québec, die zu einem der größten institutionellen Investoren des \
        Landes geworden ist."),
    ("CA_AE",
        "Ein erstes Bundesgesetz über die Arbeitslosenversicherung, 1935 von der Regierung Bennett \
        verabschiedet, wird von den Gerichten wegen der Kompetenzverteilung für ungültig erklärt. Die \
        Verfassung musste 1940 geändert werden, damit die bundesweite Arbeitslosenversicherung entstehen \
        konnte."),
    ("CA_IMPOT_FED",
        "Die Bundeseinkommensteuer wird 1917 durch das Kriegseinkommensteuergesetz (Income War Tax Act) \
        eingeführt, als vorübergehende Maßnahme zur Finanzierung des Ersten Weltkriegs dargestellt."),
    ("QC_RRQ",
        "Der RRQ ist eine Frucht der „Stillen Revolution“: 1964-1965 handelt die Regierung Jean Lesage mit \
        Ottawa das Recht auf ein eigenes System aus. Aus den angesammelten Beiträgen entsteht 1965 die \
        Caisse de dépôt et placement du Québec."),
    ("QC_RQAP",
        "Québec erhielt 2005 nach langem Tauziehen durch ein Abkommen mit Ottawa das Recht, seine eigenen \
        Elternleistungen zu verwalten; dabei erkannte der Oberste Gerichtshof im selben Jahr die \
        Bundeszuständigkeit für diese Leistungen an. Der 2006 gestartete RQAP schuf den Vätern vorbehaltene \
        Wochen, die deren Inanspruchnahme der Elternzeit stark erhöhten."),
    ("QC_IMPOT_PROV",
        "Québec ist die einzige Provinz, die ihre Einkommensteuer selbst erhebt. Maurice Duplessis schafft \
        diese Provinzsteuer 1954, um die fiskalische Autonomie Québecs gegenüber Ottawa zu behaupten."),
    ("QC_FSS",
        "Die Krankenversicherung Québecs tritt im November 1970 in Kraft. Sie löst im Oktober 1970, mitten in \
        der Oktoberkrise, einen Streik der Fachärzte aus, den die Nationalversammlung per Sondergesetz \
        beendet."),
    ("MX_IMSS",
        "Das Mexikanische Institut für Sozialversicherung wird 1943 unter Präsident Manuel Ávila Camacho \
        gegründet. Etwa die Hälfte der mexikanischen Arbeitnehmer, die in der informellen Wirtschaft tätig \
        sind, bleibt bis heute außerhalb seines Schutzes."),
    ("MX_INFONAVIT",
        "Das INFONAVIT, der Wohnungsfonds der Arbeitnehmer, wird 1972 unter Präsident Luis Echeverría \
        gegründet. Es ist zum größten Hypothekengeber Lateinamerikas geworden."),
    ("MX_RETIRO",
        "Mexiko schuf 1992 ein individuelles Altersvorsorgesparsystem, dann 1997 die Afores, private \
        Verwalter der Konten der Arbeitnehmer, nach chilenischem Vorbild."),

    // ────────────────────────────── Amérique du Sud ─────────────────────────
    ("BR_INSS",
        "Die brasilianische Sozialvorsorge geht auf das Eloy-Chaves-Gesetz von 1923 zurück, das eine \
        Rentenkasse für Eisenbahner schafft. Das INSS, ein einheitliches Institut, wird 1990 gegründet."),
    ("BR_FGTS",
        "Der FGTS wird 1966 unter dem Militärregime geschaffen, um die nach zehn Dienstjahren garantierte \
        Arbeitsplatzsicherheit zu ersetzen. Die Arbeitgeber gewannen die Freiheit zu kündigen; die \
        Arbeitnehmer ein Kapital, das sie zum Kauf einer Wohnung einsetzen konnten."),

    // ───────────────────────────────── Asie ────────────────────────────────
    ("JP_KENPO",
        "Das japanische Gesetz über die Krankenversicherung der Arbeitnehmer wird 1922 verabschiedet und ab \
        1927 angewendet. Die universelle Krankenversicherung für die gesamte Bevölkerung wird 1961 \
        verwirklicht."),
    ("JP_KOSEI",
        "Die Rentenversicherung der Arbeitnehmer entsteht 1942 während des Krieges. 2007 stellt sich heraus, \
        dass rund 50 Millionen Beitragsakten niemandem zugeordnet werden können: Der Skandal der \
        „verschwundenen Renten“ trägt zur Niederlage der ersten Regierung von Shinzō Abe bei den \
        Oberhauswahlen 2007 bei."),
    ("JP_ROUSAI",
        "Die japanische Arbeitsunfallversicherung wird 1947 geschaffen, im selben Jahr wie das \
        Arbeitsnormengesetz, im Rahmen der Nachkriegsreformen."),
    ("JP_KAIGO",
        "Die Pflegeversicherung, seit 2000 in Kraft, war eine der Antworten des Landes auf die schnellste \
        Alterung der Welt. Beiträge werden ab 40 Jahren gezahlt."),
    ("JP_KOYO",
        "Die Beschäftigungsversicherung von 1974 ersetzte die 1947 geschaffene Arbeitslosenversicherung. Sie \
        finanziert auch Hilfen zum Erhalt von Arbeitsplätzen, ein Erbe der Kultur der Lebenszeitanstellung."),
    ("JP_SHOTOKUZEI",
        "Seit 2013 und bis 2037 wird die Einkommensteuer um einen Sonderzuschlag für den Wiederaufbau von \
        2,1 % erhöht, der den Wiederaufbau nach dem Erdbeben und Tsunami vom 11. März 2011 finanziert."),
    ("JP_JUMINZEI",
        "Die Einwohnersteuer wird auf das Einkommen des Vorjahres berechnet. Berufseinsteiger zahlen sie \
        daher in ihrem ersten Arbeitsjahr nicht und stellen im Juni ihres zweiten Jahres einen Rückgang \
        ihres Nettolohns fest."),
    ("CN_GONGJIJIN",
        "Der Wohnungsfonds ist vom Central Provident Fund Singapurs inspiriert. Shanghai erprobt ihn 1991, im \
        Rahmen der Reform, die der Wohnungszuteilung durch die Arbeitseinheit ein Ende setzt."),
    ("CN_IIT",
        "Die chinesische Einkommensteuer wird 1980 mit einem Freibetrag von 800 Yuan pro Monat eingeführt, \
        der sie in der Praxis Ausländern vorbehielt. Die Reform von 2018 hebt den Freibetrag auf 5.000 Yuan \
        an und führt Abzüge für die Bildung der Kinder, Wohnen oder betagte Eltern ein."),
    ("CN_YANGLAO",
        "Die Reform der 1990er-Jahre kombiniert einen gemeinsamen Fonds und individuelle Konten. 2024 hat \
        China die erste schrittweise Anhebung seines Rentenalters seit den 1950er-Jahren eingeleitet."),
    ("KR_NPS",
        "Die koreanische Nationalrente entsteht 1988. Angesichts der absehbaren Erschöpfung ihrer Reserven \
        hat das Parlament im März 2025 eine Reform beschlossen, die den Beitragssatz schrittweise von 9 % \
        auf 13 % anhebt, die erste Erhöhung seit 1998."),
    ("KR_NHI",
        "Südkorea erreichte 1989 die universelle Krankenversicherung, nur zwölf Jahre nach Einführung der \
        Pflichtkrankenversicherung für Großunternehmen im Jahr 1977."),
    ("KR_EI",
        "Die koreanische Beschäftigungsversicherung wird 1995 eingeführt. Die Asienkrise von 1997-1998, die \
        die Arbeitslosigkeit explodieren lässt, führt zu ihrer eiligen Ausweitung auf alle Unternehmen."),
    ("KR_SANJAE",
        "Die 1964 geschaffene Arbeitsunfallversicherung ist die erste Sozialversicherung in der Geschichte \
        Südkoreas."),
    ("KR_LTC",
        "Die Pflegeversicherung wurde 2008 eingeführt. Südkorea hat eine der schnellsten Alterungen in der \
        OECD erlebt, bei der niedrigsten Geburtenrate der Welt."),
    ("IN_EPF",
        "Der Vorsorgefonds der Arbeitnehmer wird 1952 geschaffen. Er deckt nur den formellen Sektor ab, \
        während die große Mehrheit der indischen Arbeitskräfte zur informellen Wirtschaft gehört."),
    ("IN_ESI",
        "Der Employees' State Insurance Act wird 1948 verabschiedet, nur ein Jahr nach der Unabhängigkeit: \
        eines der ersten Sozialgesetze des unabhängigen Indiens."),
    ("IN_IMPOT",
        "Der Haushalt 2020 führte ein „neues Regime“ der Einkommensteuer ein, mit niedrigeren Sätzen, aber \
        ohne die meisten Abzüge. 2023 zum Standardregime geworden, lässt es dem Arbeitnehmer jedes Jahr die \
        Wahl."),
    ("AE_EXPAT",
        "Die Emirate kennen keine Einkommensteuer. Sie haben 2018 die Mehrwertsteuer und 2023 eine \
        Körperschaftsteuer von 9 % eingeführt, während Löhne weiterhin steuerfrei bleiben."),

    // ──────────────────────────────── Océanie ──────────────────────────────
    ("AU_SUPER",
        "Die Superannuation Guarantee wird 1992 unter Premierminister Paul Keating eingeführt. Die \
        verpflichtende kapitalgedeckte Altersvorsorge hat die australischen Pensionsfonds zu einem der \
        größten Altersvorsorgevermögen der Welt gemacht."),
    ("AU_MEDICARE",
        "Die universelle australische Krankenversicherung wurde zweimal geboren: Medibank, 1975 von der \
        Regierung Whitlam geschaffen und von ihrer Nachfolgerin wieder abgebaut, und Medicare, 1984 von Bob \
        Hawke wiederhergestellt und durch diese Abgabe finanziert."),
    ("AU_INCOME_TAX",
        "1942, während des Krieges, entzieht die australische Bundesregierung den Bundesstaaten das Recht, \
        Einkommensteuer zu erheben, indem sie es sich für die Dauer des Konflikts „ausleiht“. Sie hat es \
        ihnen nie zurückgegeben."),
    ("NZ_ACC",
        "Der Bericht von Richter Owen Woodhouse (1967) führt 1974 zu einem weltweit einzigartigen System: \
        Jedes Unfallopfer wird verschuldensunabhängig entschädigt, verzichtet dafür aber auf das Recht, den \
        Verantwortlichen zu verklagen."),
    ("NZ_KIWISAVER_EMP",
        "KiwiSaver wird 2007 vom Labour-Finanzminister Michael Cullen eingeführt. Der Beitritt erfolgt für \
        neue Arbeitnehmer automatisch, sie können austreten: ein oft zitiertes Beispiel für einen „Nudge“ \
        in der Verhaltensökonomie."),
];
