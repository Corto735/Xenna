// Traductions des cotisations françaises.
//
// Deux tables : libellés (`t_libelle`) et explications (`t_explication`).
// Clé = code de cotisation (ou clé synthétique pour les variantes Fillon).
// Retourne None si la paire (clé, langue) n'est pas couverte → l'appelant
// retombe sur le texte français natif.
//
// Les explications dynamiques contiennent des placeholders nommés
// (`{pmss}`, `{annee}`, `{coeff}`…) substitués par l'appelant.

/// Libellé traduit d'une cotisation, ou None si non couvert.
pub fn t_libelle(code: &str, lang: &str) -> Option<&'static str> {
    Some(match code {
        "SS_MALADIE" => match lang {
            "en" => "Health, maternity, disability and death insurance",
            "de" => "Kranken-, Mutterschafts-, Invaliditäts- und Todesfallversicherung",
            "nl" => "Ziekte-, moederschaps-, invaliditeits- en overlijdensverzekering",
            "it" => "Assicurazione malattia, maternità, invalidità, morte",
            "es" => "Seguro de enfermedad, maternidad, invalidez y muerte",
            _ => return None,
        },
        "SS_VIEILLESSE_PLAF" => match lang {
            "en" => "Old-age insurance (capped)",
            "de" => "Altersversicherung (gedeckelt)",
            "nl" => "Ouderdomsverzekering (geplafonneerd)",
            "it" => "Assicurazione vecchiaia (con massimale)",
            "es" => "Seguro de vejez (con tope)",
            _ => return None,
        },
        "SS_VIEILLESSE_DEPLAF" => match lang {
            "en" => "Old-age insurance (uncapped)",
            "de" => "Altersversicherung (ungedeckelt)",
            "nl" => "Ouderdomsverzekering (zonder plafond)",
            "it" => "Assicurazione vecchiaia (senza massimale)",
            "es" => "Seguro de vejez (sin tope)",
            _ => return None,
        },
        "FAMILLE" => match lang {
            "en" => "Family allowances",
            "de" => "Familienbeihilfen",
            "nl" => "Kinderbijslag",
            "it" => "Assegni familiari",
            "es" => "Prestaciones familiares",
            _ => return None,
        },
        "AT_MP" => match lang {
            "en" => "Occupational accidents / occupational diseases",
            "de" => "Arbeitsunfälle / Berufskrankheiten",
            "nl" => "Arbeidsongevallen / beroepsziekten",
            "it" => "Infortuni sul lavoro / malattie professionali",
            "es" => "Accidentes de trabajo / enfermedades profesionales",
            _ => return None,
        },
        "AGS" => match lang {
            "en" => "AGS — wage guarantee insurance",
            "de" => "AGS — Lohngarantieversicherung",
            "nl" => "AGS — loongarantieverzekering",
            "it" => "AGS — garanzia dei salari",
            "es" => "AGS — garantía salarial",
            _ => return None,
        },
        "CHOMAGE" => match lang {
            "en" => "Unemployment insurance",
            "de" => "Arbeitslosenversicherung",
            "nl" => "Werkloosheidsverzekering",
            "it" => "Assicurazione contro la disoccupazione",
            "es" => "Seguro de desempleo",
            _ => return None,
        },
        "CSG_DEDUCTIBLE" => match lang {
            "en" => "Deductible CSG",
            "de" => "Abziehbare CSG",
            "nl" => "Aftrekbare CSG",
            "it" => "CSG deducibile",
            "es" => "CSG deducible",
            _ => return None,
        },
        "CSG_NON_DEDUCTIBLE" => match lang {
            "en" => "Non-deductible CSG",
            "de" => "Nicht abziehbare CSG",
            "nl" => "Niet-aftrekbare CSG",
            "it" => "CSG non deducibile",
            "es" => "CSG no deducible",
            _ => return None,
        },
        "CSG_CRDS_HS" => match lang {
            "en" => "CSG/CRDS on overtime and additional hours (non-deductible)",
            "de" => "CSG/CRDS auf Über- und Mehrstunden (nicht abziehbar)",
            "nl" => "CSG/CRDS op overuren en meeruren (niet aftrekbaar)",
            "it" => "CSG/CRDS su ore straordinarie e supplementari (non deducibile)",
            "es" => "CSG/CRDS sobre horas extraordinarias y complementarias (no deducible)",
            _ => return None,
        },
        // CRDS : acronyme conservé tel quel dans toutes les langues → pas d'entrée.
        "AGIRC_ARRCO_T1" => match lang {
            "en" => "AGIRC-ARRCO Band 1",
            "de" => "AGIRC-ARRCO Tranche 1",
            "nl" => "AGIRC-ARRCO Schijf 1",
            "it" => "AGIRC-ARRCO Fascia 1",
            "es" => "AGIRC-ARRCO Tramo 1",
            _ => return None,
        },
        "AGIRC_ARRCO_T2" => match lang {
            "en" => "AGIRC-ARRCO Band 2",
            "de" => "AGIRC-ARRCO Tranche 2",
            "nl" => "AGIRC-ARRCO Schijf 2",
            "it" => "AGIRC-ARRCO Fascia 2",
            "es" => "AGIRC-ARRCO Tramo 2",
            _ => return None,
        },
        "FNAL" => match lang {
            "en" => "FNAL (housing assistance)",
            "de" => "FNAL (Wohnbeihilfe)",
            "nl" => "FNAL (huisvestingssteun)",
            "it" => "FNAL (aiuto all'alloggio)",
            "es" => "FNAL (ayuda a la vivienda)",
            _ => return None,
        },
        "FNAL_DEPLAFONNE" => match lang {
            "en" => "FNAL (housing assistance, whole salary)",
            "de" => "FNAL (Wohnbeihilfe, gesamtes Gehalt)",
            "nl" => "FNAL (huisvestingssteun, volledig loon)",
            "it" => "FNAL (aiuto all'alloggio, intero salario)",
            "es" => "FNAL (ayuda a la vivienda, salario íntegro)",
            _ => return None,
        },
        "CSA" => match lang {
            "en" => "Solidarity contribution for autonomy",
            "de" => "Solidaritätsbeitrag für Pflege und Selbstständigkeit",
            "nl" => "Solidariteitsbijdrage voor zelfredzaamheid",
            "it" => "Contributo di solidarietà per l'autonomia",
            "es" => "Contribución de solidaridad para la autonomía",
            _ => return None,
        },
        "DIALOGUE_SOCIAL" => match lang {
            "en" => "Social dialogue contribution",
            "de" => "Beitrag zum sozialen Dialog",
            "nl" => "Bijdrage voor de sociale dialoog",
            "it" => "Contributo al dialogo sociale",
            "es" => "Contribución al diálogo social",
            _ => return None,
        },
        "CPF_CDD" => match lang {
            "en" => "CPF-CDD contribution (fixed-term contracts)",
            "de" => "CPF-CDD-Beitrag (befristete Verträge)",
            "nl" => "CPF-CDD-bijdrage (tijdelijke contracten)",
            "it" => "Contributo CPF-CDD (contratti a termine)",
            "es" => "Contribución CPF-CDD (contratos temporales)",
            _ => return None,
        },
        "FORMATION_PROF" => match lang {
            "en" => "Vocational training contribution",
            "de" => "Beitrag zur beruflichen Weiterbildung",
            "nl" => "Bijdrage beroepsopleiding",
            "it" => "Contributo alla formazione professionale",
            "es" => "Contribución a la formación profesional",
            _ => return None,
        },
        "TAXE_APPRENTISSAGE" => match lang {
            "en" => "Apprenticeship tax (main part)",
            "de" => "Lehrlingsabgabe (Hauptteil)",
            "nl" => "Leerlingbelasting (hoofddeel)",
            "it" => "Tassa di apprendistato (quota principale)",
            "es" => "Impuesto de aprendizaje (parte principal)",
            _ => return None,
        },
        "TAXE_APPRENTISSAGE_SOLDE" => match lang {
            "en" => "Apprenticeship tax (balance)",
            "de" => "Lehrlingsabgabe (Restbetrag)",
            "nl" => "Leerlingbelasting (saldo)",
            "it" => "Tassa di apprendistato (saldo)",
            "es" => "Impuesto de aprendizaje (saldo)",
            _ => return None,
        },
        "TAXE_APPRENTISSAGE_AM" => match lang {
            "en" => "Apprenticeship tax (Alsace-Moselle)",
            "de" => "Lehrlingsabgabe (Elsass-Mosel)",
            "nl" => "Leerlingbelasting (Elzas-Moezel)",
            "it" => "Tassa di apprendistato (Alsazia-Mosella)",
            "es" => "Impuesto de aprendizaje (Alsacia-Mosela)",
            _ => return None,
        },
        "PEEC" => match lang {
            "en" => "Employer contribution to housing construction",
            "de" => "Arbeitgeberbeitrag zum Wohnungsbau",
            "nl" => "Werkgeversbijdrage aan woningbouw",
            "it" => "Contributo dei datori all'edilizia abitativa",
            "es" => "Participación empresarial en la construcción de vivienda",
            _ => return None,
        },
        "FORFAIT_SOCIAL_PREV" => match lang {
            "en" => "Social flat-rate levy on provident contributions",
            "de" => "Sozialpauschale auf Vorsorgebeiträge",
            "nl" => "Sociale forfaitaire heffing op voorzorgsbijdragen",
            "it" => "Forfait sociale sulla previdenza",
            "es" => "Forfait social sobre la previsión",
            _ => return None,
        },
        "VERSEMENT_MOBILITE" => match lang {
            "en" => "Mobility levy",
            "de" => "Mobilitätsabgabe",
            "nl" => "Mobiliteitsbijdrage",
            "it" => "Contributo per la mobilità",
            "es" => "Contribución de movilidad",
            _ => return None,
        },
        "MUTUELLE" => match lang {
            "en" => "Supplementary health insurance (company plan)",
            "de" => "Zusatzkrankenversicherung (Firmenvertrag)",
            "nl" => "Aanvullende ziektekostenverzekering (bedrijfsregeling)",
            "it" => "Assicurazione sanitaria integrativa (aziendale)",
            "es" => "Seguro médico complementario (de empresa)",
            _ => return None,
        },
        "PREVOYANCE_CONV_T2" => match lang {
            "en" => "Supplementary provident cover, tranche B",
            "de" => "Zusatzvorsorge, Tranche B",
            "nl" => "Aanvullende voorzorg, schijf B",
            "it" => "Previdenza integrativa, fascia B",
            "es" => "Previsión complementaria, tramo B",
            _ => return None,
        },
        "PREVOYANCE_CONV" => match lang {
            "en" => "Supplementary provident cover (incapacity, invalidity, death)",
            "de" => "Zusatzvorsorge (Arbeitsunfähigkeit, Invalidität, Tod)",
            "nl" => "Aanvullende voorzorg (arbeidsongeschiktheid, invaliditeit, overlijden)",
            "it" => "Previdenza integrativa (inabilità, invalidità, decesso)",
            "es" => "Previsión complementaria (incapacidad, invalidez, fallecimiento)",
            _ => return None,
        },
        "AGIRC_ARRCO_CEG_T2" => match lang {
            "en" => "General Equilibrium Contribution (T2)",
            "de" => "Allgemeiner Ausgleichsbeitrag (T2)",
            "nl" => "Algemene evenwichtsbijdrage (T2)",
            "it" => "Contributo di equilibrio generale (T2)",
            "es" => "Contribución de equilibrio general (T2)",
            _ => return None,
        },
        "AGIRC_ARRCO_CET_T1" => match lang {
            "en" => "Technical Equilibrium Contribution (T1)",
            "de" => "Technischer Ausgleichsbeitrag (T1)",
            "nl" => "Technische evenwichtsbijdrage (T1)",
            "it" => "Contributo di equilibrio tecnico (T1)",
            "es" => "Contribución de equilibrio técnico (T1)",
            _ => return None,
        },
        "AGIRC_ARRCO_CET_T2" => match lang {
            "en" => "Technical Equilibrium Contribution (T2)",
            "de" => "Technischer Ausgleichsbeitrag (T2)",
            "nl" => "Technische evenwichtsbijdrage (T2)",
            "it" => "Contributo di equilibrio tecnico (T2)",
            "es" => "Contribución de equilibrio técnico (T2)",
            _ => return None,
        },
        "APEC" => match lang {
            "en" => "APEC contribution (executives)",
            "de" => "APEC-Beitrag (Führungskräfte)",
            "nl" => "APEC-bijdrage (kaderleden)",
            "it" => "Contributo APEC (quadri)",
            "es" => "Cotización APEC (directivos)",
            _ => return None,
        },
        "AGIRC_ARRCO_CEG_T1" => match lang {
            "en" => "General Equilibrium Contribution (T1)",
            "de" => "Allgemeiner Ausgleichsbeitrag (T1)",
            "nl" => "Algemene evenwichtsbijdrage (T1)",
            "it" => "Contributo di equilibrio generale (T1)",
            "es" => "Contribución de equilibrio general (T1)",
            _ => return None,
        },
        "PREVOYANCE_CADRE_MIN" => match lang {
            "en" => "Minimum executive death-and-disability cover (art. 7 CCN 1947)",
            "de" => "Mindestvorsorge für Führungskräfte (Art. 7 CCN 1947)",
            "nl" => "Minimale voorzorgsverzekering kaderleden (art. 7 CCN 1947)",
            "it" => "Previdenza minima quadri (art. 7 CCN 1947)",
            "es" => "Previsión mínima de ejecutivos (art. 7 CCN 1947)",
            _ => return None,
        },
        "ALSACE_MOSELLE_MALADIE" => match lang {
            "en" => "Supplementary health insurance Alsace-Moselle (local scheme)",
            "de" => "Ergänzende Krankenversicherung Elsass-Mosel (Lokalregime)",
            "nl" => "Aanvullende ziekteverzekering Elzas-Moezel (lokaal stelsel)",
            "it" => "Assicurazione malattia integrativa Alsazia-Mosella (regime locale)",
            "es" => "Seguro de enfermedad complementario Alsacia-Mosela (régimen local)",
            _ => return None,
        },
        "REDUCTION_FILLON" => match lang {
            "en" => "General reduction of employer contributions",
            "de" => "Allgemeine Senkung der Arbeitgeberbeiträge",
            "nl" => "Algemene vermindering van werkgeversbijdragen",
            "it" => "Riduzione generale dei contributi a carico del datore di lavoro",
            "es" => "Reducción general de las cotizaciones patronales",
            _ => return None,
        },
        "ESAT_AIDE_POSTE" => match lang {
            "en" => "Job support grant — ESAT (State)",
            "de" => "Arbeitsplatzhilfe — ESAT (Staat)",
            "nl" => "Werkpleksteun — ESAT (Staat)",
            "it" => "Aiuto al posto — ESAT (Stato)",
            "es" => "Ayuda al puesto — ESAT (Estado)",
            _ => return None,
        },
        "ESAT_COMPENSATION" => match lang {
            "en" => "State compensation of charges on the job support grant",
            "de" => "Staatlicher Ausgleich der Abgaben auf die Arbeitsplatzhilfe",
            "nl" => "Staatscompensatie van de lasten op de werkpleksteun",
            "it" => "Compensazione statale degli oneri sull'aiuto al posto",
            "es" => "Compensación estatal de las cargas sobre la ayuda al puesto",
            _ => return None,
        },
        "TITRES_RESTAURANT" => match lang {
            "en" => "Meal vouchers — employee share",
            "de" => "Essensgutscheine — Arbeitnehmeranteil",
            "nl" => "Maaltijdcheques — werknemersdeel",
            "it" => "Buoni pasto — quota del dipendente",
            "es" => "Vales de comida — parte del trabajador",
            _ => return None,
        },
        "TITRES_RESTAURANT_EXCEDENT" => match lang {
            "en" => "Meal vouchers — non-exempt employer share",
            "de" => "Essensgutscheine — nicht befreiter Arbeitgeberanteil",
            "nl" => "Maaltijdcheques — niet-vrijgesteld werkgeversdeel",
            "it" => "Buoni pasto — quota datoriale non esente",
            "es" => "Vales de comida — parte empresarial no exenta",
            _ => return None,
        },
        "VERSEMENT_SANTE" => match lang {
            "en" => "Health payment (versement santé)",
            "de" => "Gesundheitszuschuss (versement santé)",
            "nl" => "Zorgvergoeding (versement santé)",
            "it" => "Contributo sanitario (versement santé)",
            "es" => "Pago de salud (versement santé)",
            _ => return None,
        },
        "TRANSPORT_PUBLIC" => match lang {
            "en" => "Public transport pass reimbursement",
            "de" => "Erstattung der ÖPNV-Zeitkarte",
            "nl" => "Vergoeding openbaar-vervoerabonnement",
            "it" => "Rimborso abbonamento ai trasporti pubblici",
            "es" => "Reembolso del abono de transporte público",
            _ => return None,
        },
        "SAISIE_SALAIRE" => match lang {
            "en" => "Wage garnishment",
            "de" => "Lohnpfändung",
            "nl" => "Loonbeslag",
            "it" => "Pignoramento dello stipendio",
            "es" => "Embargo de salario",
            _ => return None,
        },
        "PENSION_ALIMENTAIRE" => match lang {
            "en" => "Maintenance payment (deducted from pay)",
            "de" => "Unterhalt (Zahlung aus dem Lohn)",
            "nl" => "Alimentatie (betaling uit het loon)",
            "it" => "Assegno di mantenimento (pagamento sullo stipendio)",
            "es" => "Pensión alimenticia (pago sobre el salario)",
            _ => return None,
        },
        "ACOMPTE" => match lang {
            "en" => "Advance on salary",
            "de" => "Lohnabschlag",
            "nl" => "Voorschot op loon",
            "it" => "Acconto sullo stipendio",
            "es" => "Anticipo de salario",
            _ => return None,
        },
        "IDCC16_REPAS_UNIQUE" => match lang {
            "en" => "Single meal allowance",
            "de" => "Einzelmahlzeitzulage",
            "nl" => "Vergoeding enkele maaltijd",
            "it" => "Indennità di pasto unico",
            "es" => "Dieta de comida única",
            _ => return None,
        },
        "IDCC16_REPAS_UNIQUE_NUIT" => match lang {
            "en" => "Single night meal allowance",
            "de" => "Einzelmahlzeitzulage Nacht",
            "nl" => "Vergoeding enkele nachtmaaltijd",
            "it" => "Indennità di pasto unico notturno",
            "es" => "Dieta de comida única nocturna",
            _ => return None,
        },
        "IDCC16_INDEMNITE_SPECIALE" => match lang {
            "en" => "Special allowance (meal)",
            "de" => "Sonderzulage (Mahlzeit)",
            "nl" => "Bijzondere vergoeding (maaltijd)",
            "it" => "Indennità speciale (pasto)",
            "es" => "Dieta especial (comida)",
            _ => return None,
        },
        "IDCC16_CASSE_CROUTE" => match lang {
            "en" => "Snack allowance",
            "de" => "Imbisszulage",
            "nl" => "Vergoeding tussendoortje",
            "it" => "Indennità di spuntino",
            "es" => "Dieta de tentempié",
            _ => return None,
        },
        "AN_REPAS" => match lang {
            "en" => "Benefit in kind — meals",
            "de" => "Sachbezug — Mahlzeiten",
            "nl" => "Voordeel in natura — maaltijden",
            "it" => "Fringe benefit — pasti",
            "es" => "Retribución en especie — comidas",
            _ => return None,
        },
        "AN_LOGEMENT" => match lang {
            "en" => "Benefit in kind — housing",
            "de" => "Sachbezug — Wohnung",
            "nl" => "Voordeel in natura — huisvesting",
            "it" => "Fringe benefit — alloggio",
            "es" => "Retribución en especie — vivienda",
            _ => return None,
        },
        "AN_VEHICULE" => match lang {
            "en" => "Benefit in kind — vehicle",
            "de" => "Sachbezug — Fahrzeug",
            "nl" => "Voordeel in natura — voertuig",
            "it" => "Fringe benefit — veicolo",
            "es" => "Retribución en especie — vehículo",
            _ => return None,
        },
        "AN_NTIC" => match lang {
            "en" => "Benefit in kind — digital tools",
            "de" => "Sachbezug — digitale Geräte",
            "nl" => "Voordeel in natura — digitale middelen",
            "it" => "Fringe benefit — strumenti digitali",
            "es" => "Retribución en especie — herramientas digitales",
            _ => return None,
        },
        "AN_AUTRE" => match lang {
            "en" => "Benefit in kind — other",
            "de" => "Sachbezug — sonstige",
            "nl" => "Voordeel in natura — overige",
            "it" => "Fringe benefit — altro",
            "es" => "Retribución en especie — otra",
            _ => return None,
        },
        "AIDE_POSTE_EA" => match lang {
            "en" => "Employment support grant — adapted enterprise (State/ASP)",
            "de" => "Beschäftigungszuschuss — angepasstes Unternehmen (Staat/ASP)",
            "nl" => "Tewerkstellingssteun — aangepaste onderneming (Staat/ASP)",
            "it" => "Aiuto al posto di lavoro — impresa adattata (Stato/ASP)",
            "es" => "Ayuda al puesto — empresa adaptada (Estado/ASP)",
            _ => return None,
        },
        "REDUC_SAL_HS" => match lang {
            "en" => "Employee contribution reduction — overtime/extra hours",
            "de" => "Senkung der Arbeitnehmerbeiträge — Über-/Mehrstunden",
            "nl" => "Vermindering werknemersbijdragen — over-/meeruren",
            "it" => "Riduzione contributi del dipendente — ore supplementari/complementari",
            "es" => "Reducción de cotizaciones del trabajador — horas extra/complementarias",
            _ => return None,
        },
        "DFP_HS" => match lang {
            "en" => "Flat-rate employer deduction (overtime)",
            "de" => "Pauschaler Arbeitgeberabzug (Überstunden)",
            "nl" => "Forfaitaire werkgeversaftrek (overuren)",
            "it" => "Deduzione forfettaria datoriale (ore supplementari)",
            "es" => "Deducción a tanto alzado del empleador (horas extra)",
            _ => return None,
        },
        "FPT_MALADIE" => match lang {
            "en" => "Health, maternity, disability, death (civil servants)",
            "de" => "Kranken-, Mutterschafts-, Invaliditäts-, Todesfallversicherung (Beamte)",
            "nl" => "Ziekte, moederschap, invaliditeit, overlijden (ambtenaren)",
            "it" => "Malattia, maternità, invalidità, morte (funzionari)",
            "es" => "Enfermedad, maternidad, invalidez, muerte (funcionarios)",
            _ => return None,
        },
        "FPT_ATIACL" => match lang {
            "en" => "ATIACL — temporary disability allowance",
            "de" => "ATIACL — vorübergehende Invaliditätszulage",
            "nl" => "ATIACL — tijdelijke invaliditeitsuitkering",
            "it" => "ATIACL — indennità temporanea d'invalidità",
            "es" => "ATIACL — subsidio temporal de invalidez",
            _ => return None,
        },
        "FPT_FNAL" | "FPT_FNAL_50" => match lang {
            "en" => "FNAL — housing aid",
            "de" => "FNAL — Wohngeld",
            "nl" => "FNAL — huursteun",
            "it" => "FNAL — aiuto all'alloggio",
            "es" => "FNAL — ayuda a la vivienda",
            _ => return None,
        },
        "FPT_CSA" => match lang {
            "en" => "Autonomy solidarity contribution",
            "de" => "Solidaritätsbeitrag für Selbstständigkeit im Alter",
            "nl" => "Solidariteitsbijdrage voor zelfredzaamheid",
            "it" => "Contributo di solidarietà per l'autonomia",
            "es" => "Contribución de solidaridad para la autonomía",
            _ => return None,
        },
        "FPT_CNFPT" => match lang {
            "en" => "CNFPT — staff training",
            "de" => "CNFPT — Fortbildung der Bediensteten",
            "nl" => "CNFPT — opleiding van het personeel",
            "it" => "CNFPT — formazione del personale",
            "es" => "CNFPT — formación del personal",
            _ => return None,
        },
        "FPT_CNRACL" => match lang {
            "en" => "CNRACL — Main pension (local civil service)",
            "de" => "CNRACL — Hauptrente (kommunaler öffentlicher Dienst)",
            "nl" => "CNRACL — Hoofdpensioen (lokale ambtenaren)",
            "it" => "CNRACL — Pensione principale (funzione pubblica territoriale)",
            "es" => "CNRACL — Pensión principal (función pública territorial)",
            _ => return None,
        },
        "PAYS_NON_COUVERT" => match lang {
            "en" => "Data unavailable for this year",
            "de" => "Keine Daten für dieses Jahr verfügbar",
            "nl" => "Geen gegevens beschikbaar voor dit jaar",
            "it" => "Dati non disponibili per quest'anno",
            "es" => "Datos no disponibles para este año",
            _ => return None,
        },
        _ => return None,
    })
}

/// Explication traduite d'une cotisation (ou gabarit pour les dynamiques),
/// ou None si non couvert. `key` peut être un code de cotisation ou une clé
/// synthétique (variantes Fillon).
pub fn t_explication(key: &str, lang: &str) -> Option<&'static str> {
    Some(match key {
        "SS_MALADIE" => match lang {
            "en" => "The employee health contribution was abolished on 1 January 2018 \
                (LFSS 2018). In return, the CSG was raised by 1.7 points. \
                This shift aimed to increase net pay without raising the employer's cost. \
                The employer share funds the health branch of the national health insurance.",
            "de" => "Der Arbeitnehmerbeitrag zur Krankenversicherung wurde zum 1. Januar 2018 \
                abgeschafft (LFSS 2018). Im Gegenzug wurde die CSG um 1,7 Punkte erhöht. \
                Diese Umstellung sollte das Nettogehalt erhöhen, ohne die Arbeitgeberkosten zu steigern. \
                Der Arbeitgeberanteil finanziert den Krankenzweig der Krankenkasse.",
            "nl" => "De werknemersbijdrage voor ziekte werd op 1 januari 2018 afgeschaft \
                (LFSS 2018). Als tegenprestatie werd de CSG met 1,7 punt verhoogd. \
                Deze verschuiving wilde het nettoloon verhogen zonder de werkgeverskost te verhogen. \
                Het werkgeversaandeel financiert de ziektetak van de ziekteverzekering.",
            "it" => "Il contributo malattia a carico del dipendente è stato soppresso il 1° gennaio 2018 \
                (LFSS 2018). In cambio, la CSG è stata aumentata di 1,7 punti. \
                Questo passaggio mirava ad aumentare lo stipendio netto senza accrescere il costo del datore di lavoro. \
                La quota a carico del datore finanzia il ramo malattia dell'assicurazione sanitaria.",
            "es" => "La cotización de enfermedad a cargo del trabajador se suprimió el 1 de enero de 2018 \
                (LFSS 2018). A cambio, la CSG aumentó 1,7 puntos. \
                Este cambio buscaba aumentar el salario neto sin incrementar el coste del empleador. \
                La parte patronal financia la rama de enfermedad del seguro de salud.",
            _ => return None,
        },
        // Dynamique — placeholders {pmss} {annee}
        "SS_VIEILLESSE_PLAF" => match lang {
            "en" => "This pension contribution is capped at the Monthly Social Security Ceiling \
                (PMSS = {pmss} € in {annee}). Above it, only the uncapped contribution applies. \
                The French pay-as-you-go system, created in 1945 by GPRF ordinance, \
                guarantees a pension calculated on the best 25 years (private-sector employees).",
            "de" => "Dieser Rentenbeitrag ist auf die monatliche Beitragsbemessungsgrenze der \
                Sozialversicherung begrenzt (PMSS = {pmss} € in {annee}). Darüber hinaus gilt nur \
                der ungedeckelte Beitrag. Das französische Umlagesystem, 1945 durch Verordnung der GPRF \
                geschaffen, garantiert eine Rente, die auf den besten 25 Jahren berechnet wird \
                (Beschäftigte der Privatwirtschaft).",
            "nl" => "Deze pensioenbijdrage is beperkt tot het maandelijkse plafond van de sociale \
                zekerheid (PMSS = {pmss} € in {annee}). Daarboven geldt alleen de bijdrage zonder plafond. \
                Het Franse omslagstelsel, in 1945 opgericht bij ordonnantie van de GPRF, waarborgt een \
                pensioen berekend op de beste 25 jaren (werknemers uit de privésector).",
            "it" => "Questo contributo pensionistico è limitato al massimale mensile della previdenza \
                sociale (PMSS = {pmss} € nel {annee}). Oltre tale soglia si applica solo il contributo \
                senza massimale. Il sistema francese a ripartizione, creato nel 1945 con ordinanza del GPRF, \
                garantisce una pensione calcolata sui 25 anni migliori (lavoratori del settore privato).",
            "es" => "Esta cotización de jubilación está limitada al tope mensual de la Seguridad Social \
                (PMSS = {pmss} € en {annee}). Por encima, solo se aplica la cotización sin tope. \
                El sistema francés de reparto, creado en 1945 por ordenanza del GPRF, garantiza una \
                pensión calculada sobre los 25 mejores años (asalariados del sector privado).",
            _ => return None,
        },
        "SS_VIEILLESSE_DEPLAF" => match lang {
            "en" => "Applies to the entire gross salary, with no ceiling. \
                A solidarity contribution: high earners contribute proportionally more \
                to fund a system whose pensions are capped. \
                Principle of universality of Social Security (1946 Preamble).",
            "de" => "Gilt für das gesamte Bruttogehalt, ohne Obergrenze. \
                Solidaritätsbeitrag: hohe Gehälter tragen anteilig mehr bei, \
                um ein System zu finanzieren, dessen Renten gedeckelt sind. \
                Grundsatz der Universalität der Sozialversicherung (Präambel von 1946).",
            "nl" => "Geldt op het volledige brutoloon, zonder plafond. \
                Solidariteitsbijdrage: hoge lonen dragen evenredig meer bij \
                om een stelsel te financieren waarvan de pensioenen geplafonneerd zijn. \
                Beginsel van universaliteit van de sociale zekerheid (Preambule van 1946).",
            "it" => "Si applica sull'intero stipendio lordo, senza massimale. \
                Contributo solidale: i redditi alti contribuiscono proporzionalmente di più \
                per finanziare un sistema le cui pensioni sono soggette a massimale. \
                Principio di universalità della previdenza sociale (Preambolo del 1946).",
            "es" => "Se aplica sobre la totalidad del salario bruto, sin tope. \
                Cotización solidaria: los salarios altos contribuyen proporcionalmente más \
                para financiar un sistema cuyas pensiones tienen tope. \
                Principio de universalidad de la Seguridad Social (Preámbulo de 1946).",
            _ => return None,
        },
        "FAMILLE" => match lang {
            "en" => "Funds family benefits (allowances, nurseries, childcare support). \
                Full rate: 5.25%. From 2015 to 2025, a reduced rate of 3.45% applied below a pay \
                threshold (1.6, then 3.5, then 3.3 SMIC); it was abolished in 2026, the relief now \
                going through the general reduction. \
                A French pro-birth policy dating from the interwar period, institutionalised in 1945.",
            "de" => "Finanziert Familienleistungen (Beihilfen, Kinderkrippen, Betreuungshilfe). \
                Voller Satz: 5,25 %. Von 2015 bis 2025 galt unterhalb einer Entgeltschwelle \
                (1,6, dann 3,5, dann 3,3 SMIC) ein ermäßigter Satz von 3,45 %; er wurde 2026 \
                abgeschafft, die Entlastung läuft nun über die allgemeine Ermäßigung. \
                Französische Geburtenförderpolitik aus der Zwischenkriegszeit, 1945 institutionalisiert.",
            "nl" => "Financiert gezinsuitkeringen (toelagen, kinderdagverblijven, opvanghulp). \
                Vol tarief: 5,25%. Van 2015 tot 2025 gold onder een loondrempel (1,6, daarna 3,5, \
                daarna 3,3 SMIC) een verlaagd tarief van 3,45%; het is in 2026 afgeschaft, de \
                verlichting loopt nu via de algemene vermindering. \
                Frans geboortebevorderingsbeleid uit het interbellum, geïnstitutionaliseerd in 1945.",
            "it" => "Finanzia le prestazioni familiari (assegni, asili nido, sostegno alla custodia). \
                Aliquota piena: 5,25%. Dal 2015 al 2025 si applicava un'aliquota ridotta del 3,45% \
                sotto una soglia retributiva (1,6, poi 3,5, poi 3,3 SMIC); è stata soppressa nel \
                2026, lo sgravio passa ora dalla riduzione generale. \
                Politica natalista francese risalente al periodo tra le due guerre, istituzionalizzata nel 1945.",
            "es" => "Financia las prestaciones familiares (subsidios, guarderías, ayuda al cuidado). \
                Tipo pleno: 5,25%. De 2015 a 2025 se aplicaba un tipo reducido del 3,45% por debajo \
                de un umbral salarial (1,6, luego 3,5, luego 3,3 SMIC); se suprimió en 2026 y la \
                rebaja pasa ahora por la reducción general. \
                Política natalista francesa del período de entreguerras, institucionalizada en 1945.",
            _ => return None,
        },
        "AT_MP" => match lang {
            "en" => "Rate set by the CARSAT according to the company's risk code \
                (sector of activity, past claims). Entirely borne by the employer: \
                principle of employer liability introduced by the Act of 9 April 1898, \
                the first social law recognising the employer's liability without proven fault.",
            "de" => "Satz von der CARSAT nach dem Risikocode des Unternehmens festgelegt \
                (Branche, frühere Schadensfälle). Vollständig vom Arbeitgeber getragen: \
                Grundsatz der Arbeitgeberhaftung, eingeführt durch das Gesetz vom 9. April 1898, \
                das erste Sozialgesetz, das die Haftung des Arbeitgebers ohne nachgewiesenes Verschulden anerkennt.",
            "nl" => "Tarief vastgesteld door de CARSAT volgens de risicocode van de onderneming \
                (sector, schadeverleden). Volledig ten laste van de werkgever: \
                beginsel van werkgeversaansprakelijkheid ingevoerd door de wet van 9 april 1898, \
                de eerste sociale wet die de aansprakelijkheid van de werkgever zonder bewezen fout erkent.",
            "it" => "Aliquota fissata dalla CARSAT in base al codice di rischio dell'impresa \
                (settore di attività, sinistrosità passata). Interamente a carico del datore di lavoro: \
                principio di responsabilità datoriale introdotto dalla legge del 9 aprile 1898, \
                prima legge sociale a riconoscere la responsabilità del datore senza colpa provata.",
            "es" => "Tipo fijado por la CARSAT según el código de riesgo de la empresa \
                (sector de actividad, siniestralidad pasada). Íntegramente a cargo del empleador: \
                principio de responsabilidad patronal instaurado por la ley del 9 de abril de 1898, \
                primera ley social que reconoce la responsabilidad del empleador sin culpa probada.",
            _ => return None,
        },
        "CHOMAGE" => match lang {
            "en" => "Since 2018, the employee unemployment contribution has been abolished \
                and offset by the CSG increase. Only the employer share remains, \
                capped at 4 PMSS. Unemployment insurance (UNEDIC) has been managed jointly \
                by unions and employers since 1958.",
            "de" => "Seit 2018 ist der Arbeitnehmerbeitrag zur Arbeitslosenversicherung abgeschafft \
                und durch die CSG-Erhöhung ausgeglichen. Nur der Arbeitgeberanteil bleibt bestehen, \
                begrenzt auf 4 PMSS. Die Arbeitslosenversicherung (UNEDIC) wird seit 1958 paritätisch verwaltet.",
            "nl" => "Sinds 2018 is de werknemersbijdrage voor werkloosheid afgeschaft \
                en gecompenseerd door de CSG-verhoging. Alleen het werkgeversaandeel blijft bestaan, \
                geplafonneerd op 4 PMSS. De werkloosheidsverzekering (UNEDIC) wordt sinds 1958 paritair beheerd.",
            "it" => "Dal 2018 il contributo disoccupazione a carico del dipendente è stato soppresso \
                e compensato dall'aumento della CSG. Resta solo la quota a carico del datore, \
                con massimale a 4 PMSS. L'assicurazione contro la disoccupazione (UNEDIC) è gestita \
                in modo paritetico dal 1958.",
            "es" => "Desde 2018, la cotización de desempleo a cargo del trabajador se ha suprimido \
                y compensado con la subida de la CSG. Solo subsiste la parte patronal, \
                con tope de 4 PMSS. El seguro de desempleo (UNEDIC) se gestiona de forma paritaria desde 1958.",
            _ => return None,
        },
        "CSG_DEDUCTIBLE" => match lang {
            "en" => "The CSG (General Social Contribution) was created in 1991 \
                by Michel Rocard to diversify the funding of Social Security \
                beyond salaried work (capital income included). The deductible portion \
                is subtracted from income taxable for income tax. \
                The base is 98.25% of gross (a 1.75% allowance for professional expenses).",
            "de" => "Die CSG (Allgemeiner Sozialbeitrag) wurde 1991 von Michel Rocard geschaffen, \
                um die Finanzierung der Sozialversicherung über die Erwerbsarbeit hinaus zu \
                diversifizieren (einschließlich Kapitalerträge). Der abziehbare Teil wird vom \
                einkommensteuerpflichtigen Einkommen abgezogen. \
                Die Bemessungsgrundlage beträgt 98,25 % des Bruttos (1,75 % Pauschale für Werbungskosten).",
            "nl" => "De CSG (Algemene Sociale Bijdrage) werd in 1991 ingevoerd door Michel Rocard \
                om de financiering van de sociale zekerheid te diversifiëren voorbij de loonarbeid \
                (kapitaalinkomsten inbegrepen). Het aftrekbare deel wordt afgetrokken van het belastbaar inkomen. \
                De grondslag bedraagt 98,25% van het bruto (1,75% aftrek voor beroepskosten).",
            "it" => "La CSG (Contributo Sociale Generalizzato) è stata creata nel 1991 da Michel Rocard \
                per diversificare il finanziamento della previdenza sociale oltre il lavoro dipendente \
                (redditi da capitale inclusi). La parte deducibile è sottratta dal reddito imponibile IRPEF. \
                La base è il 98,25% del lordo (abbattimento dell'1,75% per spese professionali).",
            "es" => "La CSG (Contribución Social Generalizada) fue creada en 1991 por Michel Rocard \
                para diversificar la financiación de la Seguridad Social más allá del trabajo asalariado \
                (rentas del capital incluidas). La parte deducible se resta de la renta sujeta al IRPF. \
                La base es el 98,25% del bruto (reducción del 1,75% por gastos profesionales).",
            _ => return None,
        },
        "CSG_NON_DEDUCTIBLE" => match lang {
            "en" => "Fraction of CSG not deductible from taxable income: it amounts to \
                a pure tax on the salary. Raised by 1.7 points in 2018 (LFSS 2018) \
                in exchange for the abolition of the employee health and unemployment contributions.",
            "de" => "Anteil der CSG, der nicht vom steuerpflichtigen Einkommen abziehbar ist: \
                er stellt eine reine Steuer auf das Gehalt dar. 2018 um 1,7 Punkte erhöht (LFSS 2018) \
                im Gegenzug zur Abschaffung der Arbeitnehmerbeiträge zur Kranken- und Arbeitslosenversicherung.",
            "nl" => "Fractie van de CSG die niet aftrekbaar is van het belastbaar inkomen: \
                het is een zuivere belasting op het loon. In 2018 met 1,7 punt verhoogd (LFSS 2018) \
                in ruil voor de afschaffing van de werknemersbijdragen ziekte en werkloosheid.",
            "it" => "Frazione di CSG non deducibile dal reddito imponibile: costituisce \
                un'imposta secca sullo stipendio. Aumentata di 1,7 punti nel 2018 (LFSS 2018) \
                in cambio della soppressione dei contributi malattia e disoccupazione a carico del dipendente.",
            "es" => "Fracción de la CSG no deducible de la renta imponible: constituye \
                un impuesto puro sobre el salario. Aumentada 1,7 puntos en 2018 (LFSS 2018) \
                a cambio de la supresión de las cotizaciones de enfermedad y desempleo del trabajador.",
            _ => return None,
        },
        "CRDS" => match lang {
            "en" => "The CRDS (Contribution to the Repayment of the Social Debt, 0.5%) \
                was created in 1996 by Alain Juppé to repay the Social Security debt \
                through the CADES. Meant to last 13 years, it still exists. \
                Not deductible from income tax.",
            "de" => "Die CRDS (Beitrag zur Tilgung der Sozialschuld, 0,5 %) wurde 1996 \
                von Alain Juppé geschaffen, um die Schulden der Sozialversicherung über die CADES \
                zu tilgen. Eigentlich auf 13 Jahre angelegt, besteht sie bis heute. \
                Nicht von der Einkommensteuer abziehbar.",
            "nl" => "De CRDS (Bijdrage tot terugbetaling van de sociale schuld, 0,5%) \
                werd in 1996 ingevoerd door Alain Juppé om de schuld van de sociale zekerheid \
                via de CADES af te lossen. Bedoeld voor 13 jaar, bestaat ze nog steeds. \
                Niet aftrekbaar van de inkomstenbelasting.",
            "it" => "La CRDS (Contributo al Rimborso del Debito Sociale, 0,5%) è stata creata \
                nel 1996 da Alain Juppé per rimborsare il debito della previdenza sociale \
                tramite la CADES. Prevista per durare 13 anni, esiste tuttora. \
                Non deducibile dall'IRPEF.",
            "es" => "La CRDS (Contribución al Reembolso de la Deuda Social, 0,5%) fue creada \
                en 1996 por Alain Juppé para reembolsar la deuda de la Seguridad Social \
                a través de la CADES. Prevista para durar 13 años, todavía existe. \
                No deducible del IRPF.",
            _ => return None,
        },
        // Dynamique — placeholder {pmss}
        "AGIRC_ARRCO_T1" => match lang {
            "en" => "AGIRC-ARRCO: 2019 merger of the executive (AGIRC, 1947) and \
                non-executive (ARRCO, 1961) schemes. Points-based system. \
                Band 1 = salary up to the PMSS ({pmss} €).",
            "de" => "AGIRC-ARRCO: Fusion 2019 der Systeme für Führungskräfte (AGIRC, 1947) \
                und Nicht-Führungskräfte (ARRCO, 1961). Punktesystem. \
                Tranche 1 = Gehalt bis zur PMSS ({pmss} €).",
            "nl" => "AGIRC-ARRCO: fusie in 2019 van de stelsels voor kaderleden (AGIRC, 1947) \
                en niet-kaderleden (ARRCO, 1961). Puntensysteem. \
                Schijf 1 = loon tot de PMSS ({pmss} €).",
            "it" => "AGIRC-ARRCO: fusione nel 2019 dei regimi quadri (AGIRC, 1947) \
                e non quadri (ARRCO, 1961). Sistema a punti. \
                Fascia 1 = retribuzione fino al PMSS ({pmss} €).",
            "es" => "AGIRC-ARRCO: fusión en 2019 de los regímenes de ejecutivos (AGIRC, 1947) \
                y no ejecutivos (ARRCO, 1961). Sistema por puntos. \
                Tramo 1 = salario hasta el PMSS ({pmss} €).",
            _ => return None,
        },
        "AGIRC_ARRCO_T2" => match lang {
            "en" => "Band 2: portion of salary between 1 and 8 PMSS. \
                Higher rate as it targets mid-to-high salaries. \
                Managed jointly (unions and employers).",
            "de" => "Tranche 2: Gehaltsanteil zwischen 1 und 8 PMSS. \
                Höherer Satz, da auf mittlere bis hohe Gehälter ausgerichtet. \
                Paritätisch verwaltet (Gewerkschaften und Arbeitgeber).",
            "nl" => "Schijf 2: gedeelte van het loon tussen 1 en 8 PMSS. \
                Hoger tarief omdat het gericht is op midden- tot hoge lonen. \
                Paritair beheerd (vakbonden en werkgevers).",
            "it" => "Fascia 2: quota di retribuzione tra 1 e 8 PMSS. \
                Aliquota più elevata perché mira alle retribuzioni medio-alte. \
                Gestita in modo paritetico (sindacati e datori di lavoro).",
            "es" => "Tramo 2: fracción del salario entre 1 y 8 PMSS. \
                Tipo más elevado porque se dirige a los salarios medios y altos. \
                Gestionado de forma paritaria (sindicatos y patronal).",
            _ => return None,
        },
        "FNAL" => match lang {
            "en" => "Contribution to the National Housing Assistance Fund, which funds personal housing benefits: 0.10% up to the ceiling below 50 employees (20 before 2020), 0.50% on the whole salary above. Covered by the general reduction.",
            "de" => "Beitrag zum Nationalen Wohnbeihilfefonds, der die persönlichen Wohnbeihilfen finanziert: 0,10 % bis zur Bemessungsgrenze unter 50 Beschäftigten (vor 2020: 20), 0,50 % auf das gesamte Gehalt darüber. Von der allgemeinen Ermäßigung gedeckt.",
            "nl" => "Bijdrage aan het Nationaal Fonds voor huisvestingssteun, dat de persoonlijke woonuitkeringen financiert: 0,10% tot het plafond onder 50 werknemers (20 vóór 2020), 0,50% op het volledige loon daarboven. Gedekt door de algemene vermindering.",
            "it" => "Contributo al Fondo nazionale di aiuto all'alloggio, che finanzia gli aiuti personali per l'alloggio: 0,10% entro il massimale sotto i 50 dipendenti (20 prima del 2020), 0,50% sull'intero salario oltre. Coperto dalla riduzione generale.",
            "es" => "Contribución al Fondo nacional de ayuda a la vivienda, que financia las ayudas personales a la vivienda: 0,10 % hasta el tope por debajo de 50 asalariados (20 antes de 2020), 0,50 % sobre todo el salario por encima. Cubierta por la reducción general.",
            _ => return None,
        },
        "CSA" => match lang {
            "en" => "Solidarity contribution for autonomy, created in 2004 after the 2003 heatwave in return for the solidarity day: it funds support for elderly and disabled people who have lost autonomy. Covered by the general reduction.",
            "de" => "Solidaritätsbeitrag für Selbstständigkeit, 2004 nach der Hitzewelle von 2003 als Gegenstück zum Solidaritätstag eingeführt: Er finanziert die Unterstützung pflegebedürftiger älterer und behinderter Menschen. Von der allgemeinen Ermäßigung gedeckt.",
            "nl" => "Solidariteitsbijdrage voor zelfredzaamheid, ingevoerd in 2004 na de hittegolf van 2003, als tegenhanger van de solidariteitsdag: ze financiert de ondersteuning van ouderen en personen met een handicap die hun zelfredzaamheid verliezen. Gedekt door de algemene vermindering.",
            "it" => "Contributo di solidarietà per l'autonomia, creato nel 2004 dopo la canicola del 2003, in cambio della giornata di solidarietà: finanzia l'assistenza alle persone anziane e disabili non autosufficienti. Coperto dalla riduzione generale.",
            "es" => "Contribución de solidaridad para la autonomía, creada en 2004 tras la ola de calor de 2003, como contrapartida de la jornada de solidaridad: financia la atención a la pérdida de autonomía de personas mayores y con discapacidad. Cubierta por la reducción general.",
            _ => return None,
        },
        "DIALOGUE_SOCIAL" => match lang {
            "en" => "Contribution to the joint fund that finances employee trade unions and employer organisations, created in 2015.",
            "de" => "Beitrag zum paritätischen Fonds, der Gewerkschaften und Arbeitgeberverbände finanziert, 2015 eingeführt.",
            "nl" => "Bijdrage aan het paritaire fonds dat vakbonden en werkgeversorganisaties financiert, ingevoerd in 2015.",
            "it" => "Contributo al fondo paritetico che finanzia i sindacati dei lavoratori e le organizzazioni dei datori di lavoro, creato nel 2015.",
            "es" => "Contribución al fondo paritario que financia los sindicatos de trabajadores y las organizaciones empresariales, creada en 2015.",
            _ => return None,
        },
        "CPF_CDD" => match lang {
            "en" => "CPF-CDD contribution: 1% of the pay subject to contributions of employees on fixed-term contracts, paid to France compétences to fund the personal training account. Seasonal contracts and training or work-study contracts (employment support contract, apprenticeship, professionalisation) are excluded.",
            "de" => "CPF-CDD-Beitrag: 1 % des beitragspflichtigen Entgelts von Beschäftigten mit befristetem Vertrag, an France compétences gezahlt zur Finanzierung des persönlichen Weiterbildungskontos. Saisonverträge sowie Ausbildungs- oder duale Verträge (Beschäftigungsförderungsvertrag, Lehre, Professionalisierung) sind ausgenommen.",
            "nl" => "CPF-CDD-bijdrage: 1% van het aan premies onderworpen loon van werknemers met een tijdelijk contract, betaald aan France compétences ter financiering van de persoonlijke opleidingsrekening. Seizoenscontracten en opleidings- of duale contracten (begeleidingscontract naar werk, leercontract, professionaliseringscontract) zijn uitgesloten.",
            "it" => "Contributo CPF-CDD: 1% della retribuzione soggetta a contributi dei dipendenti a tempo determinato, versato a France compétences per finanziare il conto personale di formazione. Sono esclusi i contratti stagionali e quelli di formazione o alternanza (contratto di accompagnamento al lavoro, apprendistato, professionalizzazione).",
            "es" => "Contribución CPF-CDD: 1 % de la remuneración sujeta a cotizaciones de los asalariados con contrato temporal, abonada a France compétences para financiar la cuenta personal de formación. Quedan excluidos los contratos de temporada y los de formación o alternancia (contrato de acompañamiento en el empleo, aprendizaje, profesionalización).",
            _ => return None,
        },
        "FORMATION_PROF" => match lang {
            "en" => "Vocational training contribution: 0.55% below 11 employees (10 before 2020), 1% above. It funds training for employees and jobseekers.",
            "de" => "Beitrag zur beruflichen Weiterbildung: 0,55 % unter 11 Beschäftigten (vor 2020: 10), 1 % darüber. Er finanziert die Weiterbildung von Beschäftigten und Arbeitsuchenden.",
            "nl" => "Bijdrage beroepsopleiding: 0,55% onder 11 werknemers (10 vóór 2020), 1% daarboven. Ze financiert de opleiding van werknemers en werkzoekenden.",
            "it" => "Contributo alla formazione professionale: 0,55% sotto gli 11 dipendenti (10 prima del 2020), 1% oltre. Finanzia la formazione dei dipendenti e dei disoccupati.",
            "es" => "Contribución a la formación profesional: 0,55 % por debajo de 11 asalariados (10 antes de 2020), 1 % por encima. Financia la formación de asalariados y demandantes de empleo.",
            _ => return None,
        },
        "TAXE_APPRENTISSAGE" => match lang {
            "en" => "Apprenticeship tax: 0.68% of the payroll, of which a main part (0.59%) funding apprenticeships and a balance (0.09%) the employer allocates to training of its choice. In Alsace-Moselle: 0.44%, with no balance.",
            "de" => "Lehrlingsabgabe: 0,68 % der Lohnsumme, davon ein Hauptteil (0,59 %) zur Finanzierung der Lehre und ein Restbetrag (0,09 %), den der Arbeitgeber Ausbildungen seiner Wahl zuweist. In Elsass-Mosel: 0,44 %, ohne Restbetrag.",
            "nl" => "Leerlingbelasting: 0,68% van de loonsom, waarvan een hoofddeel (0,59%) dat het leerlingwezen financiert en een saldo (0,09%) dat de werkgever aan opleidingen naar keuze toewijst. In Elzas-Moezel: 0,44%, zonder saldo.",
            "it" => "Tassa di apprendistato: 0,68% del monte salari, di cui una quota principale (0,59%) che finanzia l'apprendistato e un saldo (0,09%) che il datore destina a formazioni di sua scelta. In Alsazia-Mosella: 0,44%, senza saldo.",
            "es" => "Impuesto de aprendizaje: 0,68 % de la masa salarial, con una parte principal (0,59 %) que financia el aprendizaje y un saldo (0,09 %) que el empleador asigna a formaciones de su elección. En Alsacia-Mosela: 0,44 %, sin saldo.",
            _ => return None,
        },
        "PEEC" => match lang {
            "en" => "Employer contribution to housing construction (the former \"1% housing\", reduced to 0.45%): due from 50 employees (20 before 2020), paid to Action Logement.",
            "de" => "Arbeitgeberbeitrag zum Wohnungsbau (das frühere „1 % logement“, auf 0,45 % gesenkt): ab 50 Beschäftigten fällig (vor 2020: 20), an Action Logement gezahlt.",
            "nl" => "Werkgeversbijdrage aan woningbouw (de vroegere \"1% huisvesting\", verlaagd tot 0,45%): verschuldigd vanaf 50 werknemers (20 vóór 2020), betaald aan Action Logement.",
            "it" => "Contributo dei datori all'edilizia abitativa (l'ex «1% alloggio», ridotto allo 0,45%): dovuto da 50 dipendenti (20 prima del 2020), versato ad Action Logement.",
            "es" => "Participación empresarial en la construcción de vivienda (el antiguo «1 % vivienda», reducido al 0,45 %): debida a partir de 50 asalariados (20 antes de 2020), pagada a Action Logement.",
            _ => return None,
        },
        "FORFAIT_SOCIAL_PREV" => match lang {
            "en" => "Social flat-rate levy of 8% on employer contributions to supplementary provident cover, due from 11 employees (10 before 2020). These contributions escape social security contributions: the levy is the counterpart.",
            "de" => "Sozialpauschale von 8 % auf die Arbeitgeberbeiträge zur Zusatzvorsorge, ab 11 Beschäftigten fällig (vor 2020: 10). Diese Beiträge sind sozialversicherungsfrei: Die Pauschale ist das Gegenstück.",
            "nl" => "Sociale forfaitaire heffing van 8% op de werkgeversbijdragen voor aanvullende voorzorg, verschuldigd vanaf 11 werknemers (10 vóór 2020). Deze bijdragen ontsnappen aan de socialezekerheidsbijdragen: de heffing is de tegenhanger.",
            "it" => "Forfait sociale dell'8% sui contributi del datore alla previdenza complementare, dovuto da 11 dipendenti (10 prima del 2020). Questi contributi sfuggono ai contributi di sicurezza sociale: il forfait ne è la contropartita.",
            "es" => "Forfait social del 8 % sobre las aportaciones empresariales a la previsión complementaria, debido a partir de 11 asalariados (10 antes de 2020). Estas aportaciones escapan a las cotizaciones de Seguridad Social: el forfait es la contrapartida.",
            _ => return None,
        },
        "VERSEMENT_MOBILITE" => match lang {
            "en" => "Mobility levy, at the rate voted by the transport authority of the workplace (entered in the settings): due from 11 employees, it funds public transport.",
            "de" => "Mobilitätsabgabe zum vom Verkehrsträger des Arbeitsorts beschlossenen Satz (in den Einstellungen eingegeben): ab 11 Beschäftigten fällig, finanziert sie den öffentlichen Nahverkehr.",
            "nl" => "Mobiliteitsbijdrage, tegen het tarief dat de vervoersautoriteit van de werkplek heeft vastgesteld (in de instellingen ingevoerd): verschuldigd vanaf 11 werknemers, financiert ze het openbaar vervoer.",
            "it" => "Contributo per la mobilità, all'aliquota votata dall'autorità dei trasporti del luogo di lavoro (inserita nelle impostazioni): dovuto da 11 dipendenti, finanzia i trasporti pubblici.",
            "es" => "Contribución de movilidad, al tipo votado por la autoridad de transporte del lugar de trabajo (introducido en los parámetros): debida a partir de 11 asalariados, financia el transporte público.",
            _ => return None,
        },
        "AT_MP_SAISI" => match lang {
            "en" => " Rate entered in the settings: the one notified to the establishment by the Carsat.",
            "de" => " In den Einstellungen eingegebener Satz: der von der Carsat dem Betrieb mitgeteilte.",
            "nl" => " Tarief ingevoerd in de instellingen: het tarief dat de Carsat aan de vestiging heeft meegedeeld.",
            "it" => " Aliquota inserita nelle impostazioni: quella notificata allo stabilimento dalla Carsat.",
            "es" => " Tipo introducido en los parámetros: el notificado al establecimiento por la Carsat.",
            _ => return None,
        },
        "MUTUELLE" => match lang {
            "en" => "Collective supplementary health insurance, mandatory in the private sector since 2016 (ANI of 11/01/2013), at least half paid by the employer. The employer share is included in the CSG/CRDS base and in your taxable income; your share is deducted from it.",
            "de" => "Kollektive Zusatzkrankenversicherung, seit 2016 in der Privatwirtschaft Pflicht (ANI vom 11.01.2013), mindestens zur Hälfte vom Arbeitgeber getragen. Der Arbeitgeberanteil gehört zur CSG/CRDS-Bemessungsgrundlage und zu Ihrem steuerpflichtigen Einkommen; Ihr Anteil wird davon abgezogen.",
            "nl" => "Collectieve aanvullende ziektekostenverzekering, sinds 2016 verplicht in de privésector (ANI van 11/01/2013), minstens voor de helft door de werkgever betaald. Het werkgeversdeel telt mee in de CSG/CRDS-grondslag en in uw belastbaar inkomen; uw deel wordt ervan afgetrokken.",
            "it" => "Assicurazione sanitaria integrativa collettiva, obbligatoria nel privato dal 2016 (ANI dell'11/01/2013), pagata almeno per metà dal datore. La quota del datore rientra nella base CSG/CRDS e nel reddito imponibile; la vostra quota ne è dedotta.",
            "es" => "Seguro médico complementario colectivo, obligatorio en el sector privado desde 2016 (ANI del 11/01/2013), financiado al menos a medias por el empleador. La parte empresarial entra en la base de la CSG/CRDS y en su renta imponible; su parte se deduce.",
            _ => return None,
        },
        "PREVOYANCE_CONV" => match lang {
            "en" => "Collective provident cover provided by the contract or the collective agreement: it supplements social security benefits in case of sick leave, invalidity or death. The employer share is included in the CSG/CRDS base but not in your taxable income; your share is deducted from it.",
            "de" => "Kollektive Vorsorge laut Vertrag oder Tarifvertrag: Sie ergänzt die Leistungen der Sozialversicherung bei Arbeitsunfähigkeit, Invalidität oder Tod. Der Arbeitgeberanteil gehört zur CSG/CRDS-Bemessungsgrundlage, nicht aber zu Ihrem steuerpflichtigen Einkommen; Ihr Anteil wird davon abgezogen.",
            "nl" => "Collectieve voorzorg volgens contract of cao: ze vult de uitkeringen van de sociale zekerheid aan bij ziekte, invaliditeit of overlijden. Het werkgeversdeel telt mee in de CSG/CRDS-grondslag maar niet in uw belastbaar inkomen; uw deel wordt ervan afgetrokken.",
            "it" => "Previdenza collettiva prevista dal contratto o dal contratto collettivo: integra le prestazioni della sicurezza sociale in caso di malattia, invalidità o decesso. La quota del datore rientra nella base CSG/CRDS ma non nel reddito imponibile; la vostra quota ne è dedotta.",
            "es" => "Previsión colectiva prevista por el contrato o el convenio colectivo: complementa las prestaciones de la Seguridad Social en caso de baja, invalidez o fallecimiento. La parte empresarial entra en la base de la CSG/CRDS pero no en su renta imponible; su parte se deduce.",
            _ => return None,
        },
        "AGIRC_ARRCO_CEG_T2" => match lang {
            "en" => "General equilibrium contribution on tranche 2 (the part of the salary between \
                1 and 8 PMSS). Like the T1 CEG, it earns no points: since 2019 it replaces the former \
                AGFF and GMP contributions, and funds retirements before 67 and the rights acquired \
                under the GMP.",
            "de" => "Allgemeiner Ausgleichsbeitrag auf Tranche 2 (Gehaltsanteil zwischen 1 und 8 PMSS). \
                Wie der CEG T1 begründet er keine Punkte: Er ersetzt seit 2019 die früheren Beiträge \
                AGFF und GMP und finanziert Renteneintritte vor 67 sowie die im Rahmen der GMP \
                erworbenen Ansprüche.",
            "nl" => "Algemene evenwichtsbijdrage op schijf 2 (het deel van het loon tussen 1 en 8 \
                PMSS). Net als de CEG T1 levert ze geen punten op: sinds 2019 vervangt ze de vroegere \
                AGFF- en GMP-bijdragen en financiert ze pensionering vóór 67 jaar en de onder de GMP \
                verworven rechten.",
            "it" => "Contributo di equilibrio generale sulla fascia 2 (quota del salario tra 1 e 8 \
                PMSS). Come il CEG T1, non genera punti: dal 2019 sostituisce i vecchi contributi AGFF \
                e GMP e finanzia i pensionamenti prima dei 67 anni e i diritti maturati con la GMP.",
            "es" => "Contribución de equilibrio general sobre el tramo 2 (parte del salario entre 1 y \
                8 PMSS). Como la CEG T1, no genera puntos: desde 2019 sustituye a las antiguas \
                cotizaciones AGFF y GMP, y financia las jubilaciones antes de los 67 años y los \
                derechos adquiridos con la GMP.",
            _ => return None,
        },
        "AGIRC_ARRCO_CET" => match lang {
            "en" => "Technical equilibrium contribution, created in 2019: due only when the salary \
                exceeds the Social Security ceiling, it then applies to tranches 1 and 2 (up to 8 \
                PMSS). It earns no points. The simulator assesses it on the month's salary; \
                Agirc-Arrco adjusts it over the year.{etp_info}",
            "de" => "Technischer Ausgleichsbeitrag, 2019 eingeführt: nur fällig, wenn das Gehalt die \
                Beitragsbemessungsgrenze der Sozialversicherung übersteigt; dann auf die Tranchen 1 \
                und 2 (bis 8 PMSS). Er begründet keine Punkte. Der Simulator beurteilt ihn nach dem \
                Monatsgehalt; Agirc-Arrco gleicht ihn über das Jahr aus.{etp_info}",
            "nl" => "Technische evenwichtsbijdrage, ingevoerd in 2019: alleen verschuldigd als het loon \
                het socialezekerheidsplafond overschrijdt, en dan op de schijven 1 en 2 (tot 8 PMSS). \
                Ze levert geen punten op. De simulator beoordeelt haar op het maandloon; Agirc-Arrco \
                regulariseert haar over het jaar.{etp_info}",
            "it" => "Contributo di equilibrio tecnico, creato nel 2019: dovuto solo quando il salario \
                supera il massimale della previdenza sociale, si applica allora alle fasce 1 e 2 \
                (fino a 8 PMSS). Non genera punti. Il simulatore lo valuta sul salario del mese; \
                Agirc-Arrco lo regolarizza sull'anno.{etp_info}",
            "es" => "Contribución de equilibrio técnico, creada en 2019: solo se debe cuando el salario \
                supera el tope de la Seguridad Social, y entonces se aplica a los tramos 1 y 2 (hasta \
                8 PMSS). No genera puntos. El simulador la evalúa sobre el salario del mes; \
                Agirc-Arrco la regulariza en el año.{etp_info}",
            _ => return None,
        },
        "APEC" => match lang {
            "en" => "Contribution to the Association for Executive Employment (APEC), due for \
                executives on the salary up to 4 PMSS. It funds career support for executives and \
                young graduates. It is collected together with supplementary pension contributions.",
            "de" => "Beitrag zur Vereinigung für die Beschäftigung von Führungskräften (APEC), fällig \
                für Führungskräfte auf das Gehalt bis 4 PMSS. Er finanziert die Laufbahnbegleitung \
                von Führungskräften und jungen Hochschulabsolventen. Er wird zusammen mit der \
                Zusatzrente erhoben.",
            "nl" => "Bijdrage aan de Vereniging voor de werkgelegenheid van kaderleden (APEC), \
                verschuldigd voor kaderleden op het loon tot 4 PMSS. Ze financiert loopbaanbegeleiding \
                van kaderleden en jonge afgestudeerden. Ze wordt samen met het aanvullend pensioen \
                geïnd.",
            "it" => "Contributo all'Associazione per l'impiego dei quadri (APEC), dovuto per i quadri \
                sul salario entro il limite di 4 PMSS. Finanzia l'accompagnamento professionale dei \
                quadri e dei giovani laureati. È riscosso insieme alla previdenza complementare.",
            "es" => "Cotización a la Asociación para el empleo de los directivos (APEC), debida por los \
                directivos sobre el salario hasta 4 PMSS. Financia el acompañamiento profesional de \
                los directivos y de los jóvenes titulados. Se recauda junto con la pensión \
                complementaria.",
            _ => return None,
        },
        "AGIRC_ARRCO_CEG_T1" => match lang {
            "en" => "Contribution that does not generate points, intended for the financial \
                balance of the AGIRC-ARRCO scheme. Created during the 2019 merger.",
            "de" => "Beitrag, der keine Punkte generiert und dem finanziellen Gleichgewicht \
                des AGIRC-ARRCO-Systems dient. Bei der Fusion 2019 geschaffen.",
            "nl" => "Bijdrage die geen punten genereert, bedoeld voor het financiële evenwicht \
                van het AGIRC-ARRCO-stelsel. Ingevoerd bij de fusie van 2019.",
            "it" => "Contributo che non genera punti, destinato all'equilibrio finanziario \
                del regime AGIRC-ARRCO. Creato in occasione della fusione del 2019.",
            "es" => "Contribución que no genera puntos, destinada al equilibrio financiero \
                del régimen AGIRC-ARRCO. Creada con motivo de la fusión de 2019.",
            _ => return None,
        },
        "PREVOYANCE_CADRE_MIN" => match lang {
            "en" => "The National Collective Agreement for Executives (14/03/1947) \
                requires employers to pay a minimum contribution of 1.5% on band A \
                to fund executives' death cover. An employer obligation unique \
                in Europe, the outcome of post-war bargaining.",
            "de" => "Der Nationale Tarifvertrag der Führungskräfte (14.03.1947) \
                verpflichtet Arbeitgeber zu einem Mindestbeitrag von 1,5 % auf Tranche A \
                zur Finanzierung der Todesfallvorsorge der Führungskräfte. Eine in Europa \
                einzigartige Arbeitgeberpflicht, Ergebnis der Nachkriegsverhandlungen.",
            "nl" => "De Nationale Collectieve Overeenkomst voor Kaderleden (14/03/1947) \
                verplicht werkgevers tot een minimumbijdrage van 1,5% op schijf A \
                om de overlijdensdekking van kaderleden te financieren. Een in Europa \
                unieke werkgeversverplichting, resultaat van naoorlogse onderhandelingen.",
            "it" => "Il Contratto Collettivo Nazionale dei Quadri (14/03/1947) \
                impone ai datori di lavoro un contributo minimo dell'1,5% sulla fascia A \
                per finanziare la copertura morte dei quadri. Obbligo datoriale unico \
                in Europa, frutto della contrattazione del dopoguerra.",
            "es" => "El Convenio Colectivo Nacional de Ejecutivos (14/03/1947) \
                impone a los empleadores una cotización mínima del 1,5% sobre el tramo A \
                para financiar la cobertura de fallecimiento de los ejecutivos. Obligación patronal única \
                en Europa, resultado de la negociación de posguerra.",
            _ => return None,
        },
        "ALSACE_MOSELLE_MALADIE" => match lang {
            "en" => "The Alsace-Moselle local scheme (local law) provides compulsory \
                supplementary health cover to employees of the Bas-Rhin (67), Haut-Rhin (68) \
                and Moselle (57) departments. This contribution, employee-only, is levied \
                on top of the general scheme. It funds reimbursement at 90% (vs. 70% in the \
                general scheme), with no co-payment for hospital stays. This scheme stems from \
                Bismarckian law in force since 1871, retained when Alsace-Lorraine returned to \
                France in 1919 (Act of 1 June 1924). Rate set each year by the local scheme's board: \
                1.50% from 01/01/2012 to 31/03/2022, 1.30% since 01/04/2022 (unchanged in 2026).",
            "de" => "Das Lokalregime Elsass-Mosel (Lokalrecht) bietet den Beschäftigten der \
                Departements Bas-Rhin (67), Haut-Rhin (68) und Moselle (57) eine obligatorische \
                ergänzende Krankenversicherung. Dieser nur vom Arbeitnehmer getragene Beitrag wird \
                zusätzlich zum allgemeinen System erhoben. Er finanziert eine Erstattung von 90 % \
                (gegenüber 70 % im allgemeinen System), ohne Selbstbeteiligung bei Krankenhausaufenthalten. \
                Dieses Regime geht auf das seit 1871 geltende bismarcksche Recht zurück, beibehalten bei \
                der Rückkehr Elsass-Lothringens zu Frankreich 1919 (Gesetz vom 1. Juni 1924). \
                Satz jährlich vom Verwaltungsrat des Lokalregimes festgelegt: \
                1,50 % vom 01.01.2012 bis 31.03.2022, 1,30 % seit 01.04.2022 (2026 unverändert).",
            "nl" => "Het lokale stelsel van de Elzas-Moezel (lokaal recht) biedt een verplichte \
                aanvullende ziekteverzekering aan werknemers van de departementen Bas-Rhin (67), \
                Haut-Rhin (68) en Moezel (57). Deze uitsluitend door de werknemer gedragen bijdrage \
                wordt bovenop het algemene stelsel geheven. Ze financiert een terugbetaling van 90% \
                (tegenover 70% in het algemene stelsel), zonder remgeld voor ziekenhuisopnames. \
                Dit stelsel stamt uit het sinds 1871 geldende bismarckiaanse recht, behouden bij de \
                terugkeer van Elzas-Lotharingen naar Frankrijk in 1919 (wet van 1 juni 1924). \
                Tarief jaarlijks vastgesteld door de raad van bestuur van het lokale stelsel: \
                1,50% van 01/01/2012 tot 31/03/2022, 1,30% sinds 01/04/2022 (ongewijzigd in 2026).",
            "it" => "Il regime locale dell'Alsazia-Mosella (diritto locale) offre una copertura \
                malattia integrativa obbligatoria ai dipendenti dei dipartimenti del Bas-Rhin (67), \
                Haut-Rhin (68) e Mosella (57). Questo contributo, esclusivamente a carico del dipendente, \
                è prelevato in aggiunta al regime generale. Finanzia un rimborso al 90% (contro il 70% \
                del regime generale), senza ticket per i ricoveri. Questo regime deriva dal diritto \
                bismarckiano vigente dal 1871, mantenuto al ritorno dell'Alsazia-Lorena alla Francia \
                nel 1919 (legge del 1° giugno 1924). Aliquota fissata ogni anno dal consiglio \
                di amministrazione del regime locale: 1,50% dal 01/01/2012 al 31/03/2022, 1,30% \
                dal 01/04/2022 (invariata nel 2026).",
            "es" => "El régimen local de Alsacia-Mosela (derecho local) ofrece una cobertura \
                de enfermedad complementaria obligatoria a los trabajadores de los departamentos del \
                Bajo Rin (67), Alto Rin (68) y Mosela (57). Esta cotización, únicamente a cargo del \
                trabajador, se recauda además del régimen general. Financia un reembolso del 90% \
                (frente al 70% del régimen general), sin copago para las hospitalizaciones. Este régimen \
                procede del derecho bismarckiano vigente desde 1871, mantenido al volver Alsacia-Lorena \
                a Francia en 1919 (ley del 1 de junio de 1924). Tipo fijado cada año por el consejo \
                de administración del régimen local: 1,50% del 01/01/2012 al 31/03/2022, 1,30% \
                desde el 01/04/2022 (sin cambios en 2026).",
            _ => return None,
        },
        // ── Réduction Fillon — gabarits dynamiques ────────────────────────────
        // Placeholders : {tmin} {tdelta} {tmax} {p} {seuil} {smic} {brut}
        //                {inner_disp} {coeff} {montant} {seuil_eur} {etp_info}
        //                {abs_info} {annee} {ref_smic}
        "REDUCTION_FILLON_PUISSANCE" => match lang {
            "en" => "[ Monthly calculation — CSS art. L241-13 ]\n\
                \n\
                Formula: C = Tmin + (Tdelta × D^P)\n\
                D = (1/2) × (threshold × monthly SMIC / gross salary − 1)\n\
                \n\
                Parameters:\n  Tmin      = {tmin}\n  Tdelta    = {tdelta}\n  Tmax      = {tmax}\n  P         = {p}\n  Threshold = {seuil} × SMIC\n\
                \n\
                D = (1/2) × ({seuil} × {smic} / {brut} − 1)\n  = {inner_disp}\n\
                \n\
                C = {tmin} + ({tdelta} × {inner_disp}^{p})\n  = {coeff}\n\
                \n\
                ▸ Monthly reduction\n\
                Reduction = gross salary × C\n          = {brut} × {coeff}\n          = {montant} €\n\
                \n\
                Vanishes at {seuil} × SMIC = {seuil_eur} €/month.{etp_info}{abs_info}\n\
                \n\
                SMIC at 01/01/{annee} used: {smic} €.\n\
                Frozen for the whole year: a mid-year SMIC increase is not passed on to the general reduction.{ref_smic}\n\
                \n\
                Fillon Act of 17/01/2003: relief on employer contributions for low wages.",
            "de" => "[ Monatliche Berechnung — CSS Art. L241-13 ]\n\
                \n\
                Formel: C = Tmin + (Tdelta × D^P)\n\
                D = (1/2) × (Schwelle × monatlicher SMIC / Bruttogehalt − 1)\n\
                \n\
                Parameter:\n  Tmin     = {tmin}\n  Tdelta   = {tdelta}\n  Tmax     = {tmax}\n  P        = {p}\n  Schwelle = {seuil} × SMIC\n\
                \n\
                D = (1/2) × ({seuil} × {smic} / {brut} − 1)\n  = {inner_disp}\n\
                \n\
                C = {tmin} + ({tdelta} × {inner_disp}^{p})\n  = {coeff}\n\
                \n\
                ▸ Monatliche Senkung\n\
                Senkung = Bruttogehalt × C\n        = {brut} × {coeff}\n        = {montant} €\n\
                \n\
                Entfällt bei {seuil} × SMIC = {seuil_eur} €/Monat.{etp_info}{abs_info}\n\
                \n\
                Zugrunde gelegter SMIC zum 01.01.{annee}: {smic} €.\n\
                Für das ganze Jahr eingefroren: eine Anhebung des SMIC im Laufe des Jahres wird nicht auf die allgemeine Senkung übertragen.{ref_smic}\n\
                \n\
                Fillon-Gesetz vom 17.01.2003: Entlastung der Arbeitgeberbeiträge bei niedrigen Löhnen.",
            "nl" => "[ Maandelijkse berekening — CSS art. L241-13 ]\n\
                \n\
                Formule: C = Tmin + (Tdelta × D^P)\n\
                D = (1/2) × (drempel × maandelijkse SMIC / brutoloon − 1)\n\
                \n\
                Parameters:\n  Tmin    = {tmin}\n  Tdelta  = {tdelta}\n  Tmax    = {tmax}\n  P       = {p}\n  Drempel = {seuil} × SMIC\n\
                \n\
                D = (1/2) × ({seuil} × {smic} / {brut} − 1)\n  = {inner_disp}\n\
                \n\
                C = {tmin} + ({tdelta} × {inner_disp}^{p})\n  = {coeff}\n\
                \n\
                ▸ Maandelijkse vermindering\n\
                Vermindering = brutoloon × C\n             = {brut} × {coeff}\n             = {montant} €\n\
                \n\
                Vervalt bij {seuil} × SMIC = {seuil_eur} €/maand.{etp_info}{abs_info}\n\
                \n\
                Gehanteerde SMIC per 01/01/{annee}: {smic} €.\n\
                Het hele jaar bevroren: een verhoging van de SMIC in de loop van het jaar wordt niet doorgerekend in de algemene vermindering.{ref_smic}\n\
                \n\
                Fillon-wet van 17/01/2003: vermindering van werkgeverslasten op lage lonen.",
            "it" => "[ Calcolo mensile — CSS art. L241-13 ]\n\
                \n\
                Formula: C = Tmin + (Tdelta × D^P)\n\
                D = (1/2) × (soglia × SMIC mensile / retribuzione lorda − 1)\n\
                \n\
                Parametri:\n  Tmin   = {tmin}\n  Tdelta = {tdelta}\n  Tmax   = {tmax}\n  P      = {p}\n  Soglia = {seuil} × SMIC\n\
                \n\
                D = (1/2) × ({seuil} × {smic} / {brut} − 1)\n  = {inner_disp}\n\
                \n\
                C = {tmin} + ({tdelta} × {inner_disp}^{p})\n  = {coeff}\n\
                \n\
                ▸ Riduzione mensile\n\
                Riduzione = retribuzione lorda × C\n          = {brut} × {coeff}\n          = {montant} €\n\
                \n\
                Si annulla a {seuil} × SMIC = {seuil_eur} €/mese.{etp_info}{abs_info}\n\
                \n\
                SMIC al 01/01/{annee} considerato: {smic} €.\n\
                Bloccato per tutto l'anno: la rivalutazione dello SMIC in corso d'anno non si riflette sulla riduzione generale.{ref_smic}\n\
                \n\
                Legge Fillon del 17/01/2003: alleggerimento degli oneri datoriali sui bassi salari.",
            "es" => "[ Cálculo mensual — CSS art. L241-13 ]\n\
                \n\
                Fórmula: C = Tmin + (Tdelta × D^P)\n\
                D = (1/2) × (umbral × SMIC mensual / salario bruto − 1)\n\
                \n\
                Parámetros:\n  Tmin   = {tmin}\n  Tdelta = {tdelta}\n  Tmax   = {tmax}\n  P      = {p}\n  Umbral = {seuil} × SMIC\n\
                \n\
                D = (1/2) × ({seuil} × {smic} / {brut} − 1)\n  = {inner_disp}\n\
                \n\
                C = {tmin} + ({tdelta} × {inner_disp}^{p})\n  = {coeff}\n\
                \n\
                ▸ Reducción mensual\n\
                Reducción = salario bruto × C\n          = {brut} × {coeff}\n          = {montant} €\n\
                \n\
                Se anula en {seuil} × SMIC = {seuil_eur} €/mes.{etp_info}{abs_info}\n\
                \n\
                SMIC a 01/01/{annee} aplicado: {smic} €.\n\
                Congelado todo el año: la revalorización del SMIC en curso de año no se traslada a la reducción general.{ref_smic}\n\
                \n\
                Ley Fillon del 17/01/2003: alivio de las cargas patronales sobre los salarios bajos.",
            _ => return None,
        },
        "REDUCTION_FILLON_LINEAIRE" => match lang {
            "en" => "[ Monthly calculation — old linear formula 2015-2018 ]\n\
                \n\
                Formula: C = (Tmax / 0.6) × (threshold × SMIC / gross − 1)\n           = ({tmax} / 0.6) × ({seuil} × {smic} / {brut} − 1)\n           = {coeff}\n\
                \n\
                ▸ Monthly reduction\n\
                Reduction = gross salary × C\n          = {brut} × {coeff}\n          = {montant} €\n\
                \n\
                Vanishes at {seuil} × SMIC = {seuil_eur} €/month.{etp_info}{abs_info}\n\
                \n\
                SMIC at 01/01/{annee} used: {smic} €.\n\
                Frozen for the whole year: a mid-year SMIC increase is not passed on to the general reduction.{ref_smic}",
            "de" => "[ Monatliche Berechnung — alte lineare Formel 2015-2018 ]\n\
                \n\
                Formel: C = (Tmax / 0,6) × (Schwelle × SMIC / Brutto − 1)\n          = ({tmax} / 0,6) × ({seuil} × {smic} / {brut} − 1)\n          = {coeff}\n\
                \n\
                ▸ Monatliche Senkung\n\
                Senkung = Bruttogehalt × C\n        = {brut} × {coeff}\n        = {montant} €\n\
                \n\
                Entfällt bei {seuil} × SMIC = {seuil_eur} €/Monat.{etp_info}{abs_info}\n\
                \n\
                Zugrunde gelegter SMIC zum 01.01.{annee}: {smic} €.\n\
                Für das ganze Jahr eingefroren: eine Anhebung des SMIC im Laufe des Jahres wird nicht auf die allgemeine Senkung übertragen.{ref_smic}",
            "nl" => "[ Maandelijkse berekening — oude lineaire formule 2015-2018 ]\n\
                \n\
                Formule: C = (Tmax / 0,6) × (drempel × SMIC / bruto − 1)\n           = ({tmax} / 0,6) × ({seuil} × {smic} / {brut} − 1)\n           = {coeff}\n\
                \n\
                ▸ Maandelijkse vermindering\n\
                Vermindering = brutoloon × C\n             = {brut} × {coeff}\n             = {montant} €\n\
                \n\
                Vervalt bij {seuil} × SMIC = {seuil_eur} €/maand.{etp_info}{abs_info}\n\
                \n\
                Gehanteerde SMIC per 01/01/{annee}: {smic} €.\n\
                Het hele jaar bevroren: een verhoging van de SMIC in de loop van het jaar wordt niet doorgerekend in de algemene vermindering.{ref_smic}",
            "it" => "[ Calcolo mensile — vecchia formula lineare 2015-2018 ]\n\
                \n\
                Formula: C = (Tmax / 0,6) × (soglia × SMIC / lordo − 1)\n           = ({tmax} / 0,6) × ({seuil} × {smic} / {brut} − 1)\n           = {coeff}\n\
                \n\
                ▸ Riduzione mensile\n\
                Riduzione = retribuzione lorda × C\n          = {brut} × {coeff}\n          = {montant} €\n\
                \n\
                Si annulla a {seuil} × SMIC = {seuil_eur} €/mese.{etp_info}{abs_info}\n\
                \n\
                SMIC al 01/01/{annee} considerato: {smic} €.\n\
                Bloccato per tutto l'anno: la rivalutazione dello SMIC in corso d'anno non si riflette sulla riduzione generale.{ref_smic}",
            "es" => "[ Cálculo mensual — antigua fórmula lineal 2015-2018 ]\n\
                \n\
                Fórmula: C = (Tmax / 0,6) × (umbral × SMIC / bruto − 1)\n           = ({tmax} / 0,6) × ({seuil} × {smic} / {brut} − 1)\n           = {coeff}\n\
                \n\
                ▸ Reducción mensual\n\
                Reducción = salario bruto × C\n          = {brut} × {coeff}\n          = {montant} €\n\
                \n\
                Se anula en {seuil} × SMIC = {seuil_eur} €/mes.{etp_info}{abs_info}\n\
                \n\
                SMIC a 01/01/{annee} aplicado: {smic} €.\n\
                Congelado todo el año: la revalorización del SMIC en curso de año no se traslada a la reducción general.{ref_smic}",
            _ => return None,
        },
        // Références de la réduction Fillon (chaîne {ref_smic}) — sans placeholder
        // Hausses du SMIC 2026 non répercutées (préfixées à {ref_smic})
        "REDUCTION_FILLON_HAUSSE_DEC_2026" => match lang {
            "en" => "\nMonthly SMIC in force this month: {smic_courant} € (increase of 01/12/2026, decree no. 2026-1082 of 25/11/2026). Like the one of 01/06/2026, this increase is not passed on to the general reduction.",
            "de" => "\nIn diesem Monat geltender monatlicher SMIC: {smic_courant} € (Anhebung zum 01.12.2026, Dekret Nr. 2026-1082 vom 25.11.2026). Wie die Anhebung zum 01.06.2026 wird sie nicht auf die allgemeine Senkung übertragen.",
            "nl" => "\nMaandelijkse SMIC die deze maand geldt: {smic_courant} € (verhoging per 01/12/2026, decreet nr. 2026-1082 van 25/11/2026). Net als die van 01/06/2026 wordt deze verhoging niet doorgerekend in de algemene vermindering.",
            "it" => "\nSMIC mensile in vigore questo mese: {smic_courant} € (aumento del 01/12/2026, decreto n. 2026-1082 del 25/11/2026). Come quello del 01/06/2026, questo aumento non si riflette sulla riduzione generale.",
            "es" => "\nSMIC mensual vigente este mes: {smic_courant} € (subida del 01/12/2026, decreto n.º 2026-1082 de 25/11/2026). Al igual que la del 01/06/2026, esta subida no se traslada a la reducción general.",
            _ => return None,
        },
        "REDUCTION_FILLON_HAUSSE_JUIN_2026" => match lang {
            "en" => "\nMonthly SMIC in force this month: {smic_courant} € (increase of 01/06/2026), not passed on to the general reduction.",
            "de" => "\nIn diesem Monat geltender monatlicher SMIC: {smic_courant} € (Anhebung zum 01.06.2026), nicht auf die allgemeine Senkung übertragen.",
            "nl" => "\nMaandelijkse SMIC die deze maand geldt: {smic_courant} € (verhoging per 01/06/2026), niet doorgerekend in de algemene vermindering.",
            "it" => "\nSMIC mensile in vigore questo mese: {smic_courant} € (aumento del 01/06/2026), non riflesso sulla riduzione generale.",
            "es" => "\nSMIC mensual vigente este mes: {smic_courant} € (subida del 01/06/2026), no trasladado a la reducción general.",
            _ => return None,
        },
        "REDUCTION_FILLON_REF_2026" => match lang {
            "en" => "\n\nRef.: decree no. 2026-509 of 12/06/2026 (OJ 14/06/2026)\nCSS art. L241-13 and D241-7.",
            "de" => "\n\nRef.: Dekret Nr. 2026-509 vom 12.06.2026 (JO 14.06.2026)\nCSS Art. L241-13 und D241-7.",
            "nl" => "\n\nRef.: decreet nr. 2026-509 van 12/06/2026 (JO 14/06/2026)\nCSS art. L241-13 en D241-7.",
            "it" => "\n\nRif.: decreto n. 2026-509 del 12/06/2026 (JO 14/06/2026)\nCSS art. L241-13 e D241-7.",
            "es" => "\n\nRef.: decreto n.º 2026-509 de 12/06/2026 (JO 14/06/2026)\nCSS art. L241-13 y D241-7.",
            _ => return None,
        },
        "REDUCTION_FILLON_REF" => match lang {
            "en" => "\n\nRef.: CSS art. L241-13 and D241-7.",
            "de" => "\n\nRef.: CSS Art. L241-13 und D241-7.",
            "nl" => "\n\nRef.: CSS art. L241-13 en D241-7.",
            "it" => "\n\nRif.: CSS art. L241-13 e D241-7.",
            "es" => "\n\nRef.: CSS art. L241-13 y D241-7.",
            _ => return None,
        },
        // Imputation de la réduction — placeholders {urssaf} {aa} {taux_u} {tmax}
        "REDUCTION_FILLON_IMPUTATION" => match lang {
            "en" => "\nAllocation: {urssaf} € against Urssaf contributions (× {taux_u} ÷ {tmax}), {aa} € against Agirc-Arrco (BOSS, general reduction §1160)",
            "de" => "\nAnrechnung: {urssaf} € auf die Urssaf-Beiträge (× {taux_u} ÷ {tmax}), {aa} € auf Agirc-Arrco (BOSS, allgemeine Ermäßigung §1160)",
            "nl" => "\nToerekening: {urssaf} € op de Urssaf-bijdragen (× {taux_u} ÷ {tmax}), {aa} € op Agirc-Arrco (BOSS, algemene vermindering §1160)",
            "it" => "\nImputazione: {urssaf} € sui contributi Urssaf (× {taux_u} ÷ {tmax}), {aa} € su Agirc-Arrco (BOSS, riduzione generale §1160)",
            "es" => "\nImputación: {urssaf} € sobre las cotizaciones Urssaf (× {taux_u} ÷ {tmax}), {aa} € sobre Agirc-Arrco (BOSS, reducción general §1160)",
            _ => return None,
        },
        // Fragment forfait jours — placeholders {jours} {smic}
        // Caisse de congés payés — placeholder {coeff}
        "REDUCTION_FILLON_CAISSE_CP" => match lang {
            "en" => "\n⚠ Employer affiliated to a paid-leave fund: coefficient increased by 100/90 → {coeff} (BOSS, general reduction §420-430)",
            "de" => "\n⚠ Arbeitgeber einer Urlaubskasse angeschlossen: Koeffizient um 100/90 erhöht → {coeff} (BOSS, allgemeine Ermäßigung §420-430)",
            "nl" => "\n⚠ Werkgever aangesloten bij een vakantiekas: coëfficiënt verhoogd met 100/90 → {coeff} (BOSS, algemene vermindering §420-430)",
            "it" => "\n⚠ Datore di lavoro affiliato a una cassa ferie: coefficiente maggiorato di 100/90 → {coeff} (BOSS, riduzione generale §420-430)",
            "es" => "\n⚠ Empleador afiliado a una caja de vacaciones: coeficiente incrementado en 100/90 → {coeff} (BOSS, reducción general §420-430)",
            _ => return None,
        },
        "REDUCTION_FILLON_FORFAIT" => match lang {
            "en" => "\n⚠ {jours}-day agreement — SMIC × {jours} ÷ 218: {smic} € (BOSS, general reduction §860)",
            "de" => "\n⚠ Pauschale von {jours} Tagen — SMIC × {jours} ÷ 218: {smic} € (BOSS, allgemeine Ermäßigung §860)",
            "nl" => "\n⚠ Forfait van {jours} dagen — SMIC × {jours} ÷ 218: {smic} € (BOSS, algemene vermindering §860)",
            "it" => "\n⚠ Forfait di {jours} giorni — SMIC × {jours} ÷ 218: {smic} € (BOSS, riduzione generale §860)",
            "es" => "\n⚠ Forfait de {jours} días — SMIC × {jours} ÷ 218: {smic} € (BOSS, reducción general §860)",
            _ => return None,
        },
        // Fragment temps partiel — placeholders {etp} {smic}
        "REDUCTION_FILLON_ETP" => match lang {
            "en" => "\n⚠ Part-time {etp} % — prorated SMIC: {smic} € (§670 BOSS)",
            "de" => "\n⚠ Teilzeit {etp} % — anteiliger SMIC: {smic} € (§670 BOSS)",
            "nl" => "\n⚠ Deeltijds {etp} % — geprorateerde SMIC: {smic} € (§670 BOSS)",
            "it" => "\n⚠ Tempo parziale {etp} % — SMIC proporzionato: {smic} € (§670 BOSS)",
            "es" => "\n⚠ Tiempo parcial {etp} % — SMIC prorrateado: {smic} € (§670 BOSS)",
            _ => return None,
        },
        // Correction du SMIC en cas d'absence — placeholders {ratio} {smic}
        // Canada — T4127 : placeholders {f5} {k2} {k4}
        "CA_T4127_NOTE" => match lang {
            "en" => "\nT4127 formula: income reduced by the additional CPP contribution ({f5} CAD); \
                credits for base CPP/EI contributions ({k2} CAD) and the Canada employment amount ({k4} CAD).",
            "de" => "\nFormel T4127: Einkommen gemindert um den CPP-Zusatzbeitrag ({f5} CAD); \
                Gutschriften für CPP/EI-Grundbeiträge ({k2} CAD) und Beschäftigungsbetrag ({k4} CAD).",
            "nl" => "\nFormule T4127: inkomen verminderd met de aanvullende CPP-bijdrage ({f5} CAD); \
                kredieten voor CPP/EI-basisbijdragen ({k2} CAD) en het arbeidsbedrag ({k4} CAD).",
            "it" => "\nFormula T4127: reddito ridotto del contributo CPP supplementare ({f5} CAD); \
                crediti per i contributi base CPP/EI ({k2} CAD) e importo per lavoro dipendente ({k4} CAD).",
            "es" => "\nFórmula T4127: renta reducida en la cotización CPP adicional ({f5} CAD); \
                créditos por cotizaciones base CPP/EI ({k2} CAD) e importe por empleo ({k4} CAD).",
            _ => return None,
        },
        // Québec — TP-1015.F : placeholders {f5} {trav}
        "QC_TP1015_NOTE" => match lang {
            "en" => "\nIncome reduced by the additional QPP contribution ({f5} CAD) and the deduction \
                for workers ({trav} CAD); no credit for base contributions (TP-1015.F).",
            "de" => "\nEinkommen gemindert um den QPP-Zusatzbeitrag ({f5} CAD) und den Abzug für \
                Erwerbstätige ({trav} CAD); keine Gutschrift für Grundbeiträge (TP-1015.F).",
            "nl" => "\nInkomen verminderd met de aanvullende QPP-bijdrage ({f5} CAD) en de aftrek voor \
                werknemers ({trav} CAD); geen krediet voor basisbijdragen (TP-1015.F).",
            "it" => "\nReddito ridotto del contributo QPP supplementare ({f5} CAD) e della deduzione per \
                lavoratori ({trav} CAD); nessun credito per i contributi base (TP-1015.F).",
            "es" => "\nRenta reducida en la cotización QPP adicional ({f5} CAD) y la deducción para \
                trabajadores ({trav} CAD); ningún crédito por cotizaciones base (TP-1015.F).",
            _ => return None,
        },
        // Portugal — table de retenue 2026 : placeholders {brut} {taux} {parcela} {ret}
        "PT_IRS_TABELA" => match lang {
            "en" => "\nWithholding applied: official mainland table I (unmarried without dependants, \
                Despacho n.º 233-A/2026): {brut} × {taux} % − {parcela} = {ret} €. The annualised \
                calculation above is indicative.",
            "de" => "\nAngewandter Abzug: amtliche Tabelle I des Festlands (unverheiratet ohne \
                Unterhaltsberechtigte, Despacho n.º 233-A/2026): {brut} × {taux} % − {parcela} = \
                {ret} €. Die obige Jahresberechnung ist nur ein Richtwert.",
            "nl" => "\nToegepaste inhouding: officiële tabel I van het vasteland (ongehuwd zonder \
                personen ten laste, Despacho n.º 233-A/2026): {brut} × {taux} % − {parcela} = \
                {ret} €. De jaarberekening hierboven is indicatief.",
            "it" => "\nRitenuta applicata: tabella ufficiale I del Continente (non coniugato senza \
                persone a carico, Despacho n.º 233-A/2026): {brut} × {taux} % − {parcela} = \
                {ret} €. Il calcolo annualizzato qui sopra è indicativo.",
            "es" => "\nRetención aplicada: tabla oficial I del Continente (no casado sin personas a \
                cargo, Despacho n.º 233-A/2026): {brut} × {taux} % − {parcela} = {ret} €. El \
                cálculo anualizado anterior es indicativo.",
            _ => return None,
        },
        "REDUCTION_FILLON_HS" => match lang {
            "en" => "\n⚠ Overtime/additional hours: SMIC increased by {heures} h × {smic_h} € → {smic} € (CSS art. D241-7)",
            "de" => "\n⚠ Über-/Mehrstunden: SMIC erhöht um {heures} Std. × {smic_h} € → {smic} € (CSS Art. D241-7)",
            "nl" => "\n⚠ Over-/meeruren: SMIC verhoogd met {heures} u × {smic_h} € → {smic} € (CSS art. D241-7)",
            "it" => "\n⚠ Ore straordinarie/supplementari: SMIC aumentato di {heures} h × {smic_h} € → {smic} € (CSS art. D241-7)",
            "es" => "\n⚠ Horas extraordinarias/complementarias: SMIC aumentado en {heures} h × {smic_h} € → {smic} € (CSS art. D241-7)",
            _ => return None,
        },
        "REDUCTION_FILLON_EFFECTIF" => match lang {
            "en" => "\n⚠ Company with at least {seuil} employees: FNAL at the full rate, maximum coefficient increased by {maj} (CSS art. D241-7; CCH art. L813-5)",
            "de" => "\n⚠ Unternehmen mit mindestens {seuil} Beschäftigten: FNAL zum vollen Satz, Höchstkoeffizient um {maj} erhöht (CSS Art. D241-7; CCH Art. L813-5)",
            "nl" => "\n⚠ Onderneming met minstens {seuil} werknemers: FNAL tegen het volle tarief, maximale coëfficiënt verhoogd met {maj} (CSS art. D241-7; CCH art. L813-5)",
            "it" => "\n⚠ Impresa con almeno {seuil} dipendenti: FNAL ad aliquota piena, coefficiente massimo aumentato di {maj} (CSS art. D241-7; CCH art. L813-5)",
            "es" => "\n⚠ Empresa con al menos {seuil} asalariados: FNAL al tipo pleno, coeficiente máximo aumentado en {maj} (CSS art. D241-7; CCH art. L813-5)",
            _ => return None,
        },
        // Composition de l'assiette CSG/CRDS — gabarits assemblés par csg_contributions.
        "CSG_ASSIETTE_BRUT" => match lang {
            "en" => "{brut} € × 98.25%",
            "de" => "{brut} € × 98,25 % (Brutto)",
            "nl" => "{brut} € × 98,25% (bruto)",
            "it" => "{brut} € × 98,25% (lordo)",
            "es" => "{brut} € × 98,25 % (bruto)",
            _ => return None,
        },
        "CSG_ASSIETTE_4PASS" => match lang {
            "en" => "{limite} € × 98.25% + {exces} € above 4 ceilings (no allowance)",
            "de" => "{limite} € × 98,25 % + {exces} € über 4 Höchstbeträgen (ohne Abschlag)",
            "nl" => "{limite} € × 98,25% + {exces} € boven 4 plafonds (zonder aftrek)",
            "it" => "{limite} € × 98,25% + {exces} € oltre 4 massimali (senza abbattimento)",
            "es" => "{limite} € × 98,25 % + {exces} € por encima de 4 topes (sin reducción)",
            _ => return None,
        },
        "CSG_ASSIETTE_PREV" => match lang {
            "en" => " + {prev} € of employer provident contributions (no allowance)",
            "de" => " + {prev} € Arbeitgeberbeiträge zur Vorsorge (ohne Abschlag)",
            "nl" => " + {prev} € werkgeversbijdragen voorzorg (zonder aftrek)",
            "it" => " + {prev} € di contributi previdenziali del datore (senza abbattimento)",
            "es" => " + {prev} € de previsión a cargo del empleador (sin reducción)",
            _ => return None,
        },
        "CSG_ASSIETTE_RUPTURE" => match lang {
            "en" => " + {indem} € of taxable severance pay (no allowance)",
            "de" => " + {indem} € beitragspflichtige Abfindung (ohne Abschlag)",
            "nl" => " + {indem} € onderworpen ontslagvergoeding (zonder aftrek)",
            "it" => " + {indem} € di indennità di risoluzione soggetta (senza abbattimento)",
            "es" => " + {indem} € de indemnización por extinción sujeta (sin reducción)",
            _ => return None,
        },
        "CSG_ASSIETTE_HS" => match lang {
            "en" => " − {hs} € × 98.25% of overtime/additional hours (separate line)",
            "de" => " − {hs} € × 98,25 % Über-/Mehrstunden (eigene Zeile)",
            "nl" => " − {hs} € × 98,25% over-/meeruren (aparte regel)",
            "it" => " − {hs} € × 98,25% di ore straordinarie/supplementari (riga a parte)",
            "es" => " − {hs} € × 98,25 % de horas extraordinarias/complementarias (línea aparte)",
            _ => return None,
        },
        "CSG_ASSIETTE_NOTE" => match lang {
            "en" => "\n\nBase for the month: {detail} = {assiette} € (CSS art. L136-1-1).",
            "de" => "\n\nBemessungsgrundlage des Monats: {detail} = {assiette} € (CSS Art. L136-1-1).",
            "nl" => "\n\nGrondslag van de maand: {detail} = {assiette} € (CSS art. L136-1-1).",
            "it" => "\n\nBase del mese: {detail} = {assiette} € (CSS art. L136-1-1).",
            "es" => "\n\nBase del mes: {detail} = {assiette} € (CSS art. L136-1-1).",
            _ => return None,
        },
        "CSG_CRDS_HS" => match lang {
            "en" => "Pay for overtime and additional hours is exempt from income tax (CGI art. 81 \
                quater). In return, the CSG and CRDS levied on it are not deductible: {csg} % CSG and \
                {crds} % CRDS, i.e. {taux} %, on 98.25% of that pay (CGI art. 154 quinquies). They \
                stay in taxable net pay.",
            "de" => "Die Vergütung von Über- und Mehrstunden ist von der Einkommensteuer befreit (CGI \
                Art. 81 quater). Im Gegenzug sind die darauf erhobene CSG und CRDS nicht abziehbar: \
                {csg} % CSG und {crds} % CRDS, also {taux} %, auf 98,25 % dieser Vergütung (CGI Art. \
                154 quinquies). Sie bleiben im steuerpflichtigen Netto.",
            "nl" => "Het loon voor overuren en meeruren is vrijgesteld van inkomstenbelasting (CGI \
                art. 81 quater). In ruil daarvoor zijn de CSG en CRDS erop niet aftrekbaar: {csg} % \
                CSG en {crds} % CRDS, samen {taux} %, op 98,25% van dat loon (CGI art. 154 \
                quinquies). Ze blijven in het belastbaar netto.",
            "it" => "La retribuzione delle ore straordinarie e supplementari è esente dall'imposta sul \
                reddito (CGI art. 81 quater). In cambio, la CSG e la CRDS che la colpiscono non sono \
                deducibili: {csg} % di CSG e {crds} % di CRDS, cioè {taux} %, sul 98,25% di tale \
                retribuzione (CGI art. 154 quinquies). Restano nel netto imponibile.",
            "es" => "La remuneración de las horas extraordinarias y complementarias está exenta del \
                impuesto sobre la renta (CGI art. 81 quater). A cambio, la CSG y la CRDS que la gravan \
                no son deducibles: {csg} % de CSG y {crds} % de CRDS, es decir {taux} %, sobre el \
                98,25 % de esa remuneración (CGI art. 154 quinquies). Permanecen en el neto imponible.",
            _ => return None,
        },
        "REDUCTION_FILLON_ABSENCE" => match lang {
            "en" => "\n⚠ Absence: SMIC corrected pro rata to pay (× {ratio}) → {smic} € (CSS art. D241-7 IV)",
            "de" => "\n⚠ Abwesenheit: SMIC anteilig zum Entgelt korrigiert (× {ratio}) → {smic} € (CSS Art. D241-7 IV)",
            "nl" => "\n⚠ Afwezigheid: SMIC gecorrigeerd naar rato van het loon (× {ratio}) → {smic} € (CSS art. D241-7 IV)",
            "it" => "\n⚠ Assenza: SMIC corretto in proporzione alla retribuzione (× {ratio}) → {smic} € (CSS art. D241-7 IV)",
            "es" => "\n⚠ Ausencia: SMIC corregido a prorrata de la remuneración (× {ratio}) → {smic} € (CSS art. D241-7 IV)",
            _ => return None,
        },
        // Taux réduit maladie / famille — placeholders {taux} {coef} {seuil} {art}
        "TX_REDUIT_NOTE" => match lang {
            "en" => "\n⚠ Reduced rate {taux} %: pay ≤ {coef} SMIC ({seuil} €), {art}",
            "de" => "\n⚠ Ermäßigter Satz {taux} %: Entgelt ≤ {coef} SMIC ({seuil} €), {art}",
            "nl" => "\n⚠ Verlaagd tarief {taux} %: loon ≤ {coef} SMIC ({seuil} €), {art}",
            "it" => "\n⚠ Aliquota ridotta {taux} %: retribuzione ≤ {coef} SMIC ({seuil} €), {art}",
            "es" => "\n⚠ Tipo reducido {taux} %: remuneración ≤ {coef} SMIC ({seuil} €), {art}",
            _ => return None,
        },
        // AGS — placeholder {etp_info}
        "AGS" => match lang {
            "en" => "The AGS pays employees the sums owed to them by an employer in receivership \
                or compulsory liquidation (wages, notice, indemnities). Employer-only contribution, \
                capped at 4 PMSS like unemployment insurance; its rate is set by the AGS board.{etp_info}",
            "de" => "Die AGS zahlt den Beschäftigten die Beträge, die ihnen ein Arbeitgeber im \
                gerichtlichen Sanierungs- oder Liquidationsverfahren schuldet (Löhne, Kündigungsfrist, \
                Abfindungen). Reiner Arbeitgeberbeitrag, wie die Arbeitslosenversicherung auf 4 PMSS \
                begrenzt; der Satz wird vom Verwaltungsrat der AGS festgelegt.{etp_info}",
            "nl" => "De AGS betaalt werknemers de bedragen die een werkgever in gerechtelijke \
                reorganisatie of vereffening hun verschuldigd is (lonen, opzegtermijn, vergoedingen). \
                Uitsluitend werkgeversbijdrage, zoals de werkloosheidsverzekering geplafonneerd op \
                4 PMSS; het tarief wordt vastgesteld door de raad van bestuur van de AGS.{etp_info}",
            "it" => "L'AGS paga ai dipendenti le somme loro dovute da un datore di lavoro in \
                amministrazione o liquidazione giudiziale (stipendi, preavviso, indennità). Contributo \
                solo a carico del datore, con massimale a 4 PMSS come l'assicurazione contro la \
                disoccupazione; l'aliquota è fissata dal consiglio di amministrazione dell'AGS.{etp_info}",
            "es" => "La AGS paga a los asalariados las cantidades que les adeuda un empleador en \
                concurso o liquidación judicial (salarios, preaviso, indemnizaciones). Cotización solo \
                patronal, con tope de 4 PMSS como el seguro de desempleo; su tipo lo fija el consejo \
                de administración de la AGS.{etp_info}",
            _ => return None,
        },
        // Fragment plafond proratisé temps partiel — placeholders {etp} {pmss}
        "PMSS_ETP_NOTE" => match lang {
            "en" => "\n⚠ Part-time {etp} % — prorated SSC ceiling: {pmss} € (reduced ceiling, CSS art. L242-1)",
            "de" => "\n⚠ Teilzeit {etp} % — anteilige Beitragsbemessungsgrenze: {pmss} € (CSS Art. L242-1)",
            "nl" => "\n⚠ Deeltijds {etp} % — geprorateerd plafond: {pmss} € (verlaagd plafond, CSS art. L242-1)",
            "it" => "\n⚠ Tempo parziale {etp} % — massimale proporzionato: {pmss} € (massimale ridotto, CSS art. L242-1)",
            "es" => "\n⚠ Tiempo parcial {etp} % — tope prorrateado: {pmss} € (tope reducido, CSS art. L242-1)",
            _ => return None,
        },
        "ESAT_AIDE_POSTE" => match lang {
            "en" => "An ESAT worker receives a guaranteed pay of between {min} and {max} of the \
                minimum wage ({smic} € for this working time). It consists of a share funded by the \
                ESAT, at least 5 % of the minimum wage (here {part} €), and a job support grant funded \
                by the State, at most {amax} of the minimum wage (here {aide} €), which falls by 0.5 \
                point per point of ESAT share above 20 % of the minimum wage. The grant is paid to \
                the ESAT and must appear on the payslip: it does not change the worker's net pay, it \
                reduces the cost borne by the ESAT.",
            "de" => "Ein Beschäftigter eines ESAT erhält eine garantierte Vergütung zwischen {min} \
                und {max} des Mindestlohns ({smic} € für diese Arbeitszeit). Sie besteht aus einem \
                vom ESAT finanzierten Anteil, mindestens 5 % des Mindestlohns (hier {part} €), und \
                einer staatlichen Arbeitsplatzhilfe von höchstens {amax} des Mindestlohns (hier \
                {aide} €), die je Prozentpunkt ESAT-Anteil über 20 % um 0,5 Punkte sinkt. Die Hilfe \
                wird an das ESAT gezahlt und muss auf der Abrechnung stehen: Sie ändert nicht den \
                Nettolohn, sie senkt die Kosten des ESAT.",
            "nl" => "Een werker in een ESAT ontvangt een gegarandeerde vergoeding tussen {min} en \
                {max} van het minimumloon ({smic} € voor deze arbeidsduur). Die bestaat uit een door \
                het ESAT gefinancierd deel, minstens 5 % van het minimumloon (hier {part} €), en een \
                werkpleksteun van de Staat, hoogstens {amax} van het minimumloon (hier {aide} €), die \
                per punt ESAT-deel boven 20 % met 0,5 punt daalt. De steun wordt aan het ESAT betaald \
                en moet op de loonstrook staan: hij verandert het nettoloon niet, hij verlaagt de \
                kosten van het ESAT.",
            "it" => "Il lavoratore di un ESAT percepisce una retribuzione garantita tra {min} e {max} \
                del salario minimo ({smic} € per questo orario). Si compone di una quota a carico \
                dell'ESAT, almeno il 5 % del salario minimo (qui {part} €), e di un aiuto al posto \
                finanziato dallo Stato, al massimo {amax} del salario minimo (qui {aide} €), che cala \
                di 0,5 punti per ogni punto di quota ESAT oltre il 20 %. L'aiuto è versato all'ESAT e \
                deve figurare in busta paga: non cambia il netto del lavoratore, riduce il costo \
                sostenuto dall'ESAT.",
            "es" => "El trabajador de un ESAT percibe una remuneración garantizada de entre {min} y \
                {max} del salario mínimo ({smic} € para esta jornada). Se compone de una parte \
                financiada por el ESAT, al menos el 5 % del salario mínimo (aquí {part} €), y de una \
                ayuda al puesto financiada por el Estado, como máximo {amax} del salario mínimo (aquí \
                {aide} €), que baja 0,5 puntos por cada punto de parte ESAT por encima del 20 %. La \
                ayuda se abona al ESAT y debe figurar en la nómina: no cambia el neto del trabajador, \
                reduce el coste que soporta el ESAT.",
            _ => return None,
        },
        "ESAT_COMPENSATION" => match lang {
            "en" => "The State reimburses the ESAT for all compulsory employer contributions due on \
                the share of the guaranteed pay equal to the job support grant: health, old-age, \
                family allowances, work accidents and supplementary pension. Here: {aide} € of grant \
                × {taux} of employer rates = {comp} €. FNAL, the mobility levy and occupational \
                health remain borne by the ESAT. No unemployment or AGS contribution and no general \
                reduction: an ESAT worker has no employment contract.",
            "de" => "Der Staat erstattet dem ESAT alle Pflichtbeiträge des Arbeitgebers auf den Teil \
                der garantierten Vergütung, der der Arbeitsplatzhilfe entspricht: Kranken-, Renten-, \
                Familien-, Unfall- und Zusatzrentenversicherung. Hier: {aide} € Hilfe × {taux} \
                Arbeitgebersätze = {comp} €. FNAL, Mobilitätsabgabe und Arbeitsmedizin trägt das \
                ESAT selbst. Kein Beitrag zur Arbeitslosenversicherung oder AGS und keine allgemeine \
                Senkung: ein ESAT-Beschäftigter hat keinen Arbeitsvertrag.",
            "nl" => "De Staat vergoedt het ESAT alle verplichte werkgeversbijdragen op het deel van \
                de gegarandeerde vergoeding dat gelijk is aan de werkpleksteun: ziekte, ouderdom, \
                gezinsbijslag, arbeidsongevallen en aanvullend pensioen. Hier: {aide} € steun × \
                {taux} werkgeverstarieven = {comp} €. FNAL, mobiliteitsheffing en arbeidsgeneeskunde \
                blijven ten laste van het ESAT. Geen werkloosheids- of AGS-bijdrage en geen algemene \
                vermindering: een ESAT-werker heeft geen arbeidscontract.",
            "it" => "Lo Stato rimborsa all'ESAT tutti i contributi datoriali obbligatori dovuti sulla \
                quota della retribuzione garantita pari all'aiuto al posto: malattia, vecchiaia, \
                assegni familiari, infortuni sul lavoro e previdenza complementare. Qui: {aide} € di \
                aiuto × {taux} di aliquote datoriali = {comp} €. FNAL, contributo mobilità e medicina \
                del lavoro restano a carico dell'ESAT. Nessun contributo di disoccupazione o AGS e \
                nessuna riduzione generale: il lavoratore di un ESAT non ha un contratto di lavoro.",
            "es" => "El Estado reembolsa al ESAT todas las cotizaciones patronales obligatorias \
                debidas sobre la parte de la remuneración garantizada igual a la ayuda al puesto: \
                enfermedad, vejez, prestaciones familiares, accidentes de trabajo y pensión \
                complementaria. Aquí: {aide} € de ayuda × {taux} de tipos patronales = {comp} €. El \
                FNAL, la contribución de movilidad y la medicina del trabajo quedan a cargo del ESAT. \
                Sin cotización por desempleo ni AGS y sin reducción general: el trabajador de un ESAT \
                no tiene contrato de trabajo.",
            _ => return None,
        },
        "TITRES_RESTAURANT_SANS_VALEUR" => match lang {
            "en" => "Face value of the voucher not entered: nothing is calculated.",
            "de" => "Nennwert des Gutscheins nicht erfasst: es wird nichts berechnet.",
            "nl" => "Nominale waarde van de cheque niet ingevuld: er wordt niets berekend.",
            "it" => "Valore facciale del buono non inserito: non si calcola nulla.",
            "es" => "Valor facial del vale no introducido: no se calcula nada.",
            _ => return None,
        },
        "TITRES_RESTAURANT_HORS_FOURCHETTE" => match lang {
            "en" => "The employer must fund between 50 % and 60 % of the voucher's value (service-public \
                F21059): {pct} % entered, line refused.",
            "de" => "Der Arbeitgeber muss zwischen 50 % und 60 % des Gutscheinwerts tragen (service-public \
                F21059): {pct} % erfasst, Zeile abgelehnt.",
            "nl" => "De werkgever moet tussen 50 % en 60 % van de waarde van de cheque betalen (service-public \
                F21059): {pct} % ingevuld, regel geweigerd.",
            "it" => "Il datore di lavoro deve finanziare tra il 50 % e il 60 % del valore del buono (service-public \
                F21059): {pct} % inseriti, riga rifiutata.",
            "es" => "El empleador debe financiar entre el 50 % y el 60 % del valor del vale (service-public \
                F21059): {pct} % introducidos, línea rechazada.",
            _ => return None,
        },
        "TITRES_RESTAURANT_SANS_PLAFOND" => match lang {
            "en" => "No exemption limit is built in for this date: only 2026 vouchers are covered \
                (service-public F21059). Line left at 0 rather than invented.",
            "de" => "Für dieses Datum ist keine Befreiungsgrenze hinterlegt: nur die Gutscheine 2026 sind \
                abgedeckt (service-public F21059). Zeile bleibt bei 0, statt erfunden zu werden.",
            "nl" => "Voor deze datum is geen vrijstellingsgrens opgenomen: alleen de cheques van 2026 zijn \
                gedekt (service-public F21059). Regel op 0 gelaten in plaats van verzonnen.",
            "it" => "Nessun limite di esenzione è integrato per questa data: sono coperti solo i buoni 2026 \
                (service-public F21059). Riga lasciata a 0 anziché inventata.",
            "es" => "No hay ningún límite de exención integrado para esta fecha: solo se cubren los vales de \
                2026 (service-public F21059). Línea dejada en 0 en lugar de inventada.",
            _ => return None,
        },
        "TITRES_RESTAURANT" => match lang {
            "en" => "{n} vouchers of {valeur}, funded at {pct} % by the employer ({patronal} per voucher): \
                the employee pays the rest, {salarial} per voucher, deducted here from net pay. The \
                employer share is exempt from contributions up to {limite} per voucher (2026 vouchers, \
                service-public F21059): {exonere} this month, added to the employer cost, outside gross \
                pay. One voucher per meal included in the daily working hours. Deducting it from net pay \
                is payroll practice: the fact sheet only says that this rest is borne by the employee.",
            "de" => "{n} Gutscheine zu {valeur}, zu {pct} % vom Arbeitgeber finanziert ({patronal} je \
                Gutschein): den Rest, {salarial} je Gutschein, trägt der Arbeitnehmer; er wird hier vom \
                Nettolohn einbehalten. Der Arbeitgeberanteil ist bis {limite} je Gutschein beitragsfrei \
                (Gutscheine 2026, service-public F21059): {exonere} in diesem Monat, den Arbeitgeberkosten \
                zugerechnet, außerhalb des Bruttos. Ein Gutschein je Mahlzeit innerhalb der täglichen \
                Arbeitszeit. Der Einbehalt vom Netto ist Abrechnungspraxis: das Merkblatt sagt nur, dass \
                dieser Rest den Arbeitnehmer trifft.",
            "nl" => "{n} cheques van {valeur}, voor {pct} % betaald door de werkgever ({patronal} per \
                cheque): de werknemer betaalt de rest, {salarial} per cheque, hier ingehouden op het \
                nettoloon. Het werkgeversdeel is vrij van bijdragen tot {limite} per cheque (cheques 2026, \
                service-public F21059): {exonere} deze maand, bij de werkgeverskosten geteld, buiten het \
                bruto. Eén cheque per maaltijd binnen de dagelijkse werktijd. Inhouding op het netto is \
                de praktijk van de loonadministratie: de fiche zegt alleen dat deze rest voor de werknemer is.",
            "it" => "{n} buoni da {valeur}, finanziati al {pct} % dal datore di lavoro ({patronal} per \
                buono): il dipendente paga il resto, {salarial} per buono, trattenuto qui sul netto. La \
                quota datoriale è esente da contributi entro {limite} per buono (buoni 2026, \
                service-public F21059): {exonere} questo mese, aggiunti al costo del datore, fuori dal \
                lordo. Un buono per pasto compreso nell'orario di lavoro giornaliero. La trattenuta sul \
                netto è prassi delle buste paga: la scheda dice solo che questo resto è a carico del dipendente.",
            "es" => "{n} vales de {valeur}, financiados al {pct} % por el empleador ({patronal} por vale): \
                el trabajador paga el resto, {salarial} por vale, descontado aquí del neto. La parte \
                empresarial está exenta de cotizaciones hasta {limite} por vale (vales 2026, \
                service-public F21059): {exonere} este mes, sumados al coste empresarial, fuera del \
                bruto. Un vale por comida incluida en el horario de trabajo diario. Descontarlo del neto \
                es práctica de nómina: la ficha solo dice que este resto corre a cargo del trabajador.",
            _ => return None,
        },
        "TITRES_RESTAURANT_AU_DELA" => match lang {
            "en" => "The employer share exceeds this limit by {excedent} per voucher: the excess is added \
                back to gross pay (benefit line).",
            "de" => "Der Arbeitgeberanteil überschreitet diese Grenze um {excedent} je Gutschein: der \
                Überschuss wird dem Brutto zugerechnet (Sachbezugszeile).",
            "nl" => "Het werkgeversdeel overschrijdt deze grens met {excedent} per cheque: het surplus wordt \
                bij het bruto opgeteld (regel voordeel in natura).",
            "it" => "La quota datoriale supera questo limite di {excedent} per buono: l'eccedenza è \
                reintegrata nel lordo (riga di fringe benefit).",
            "es" => "La parte empresarial supera este límite en {excedent} por vale: el exceso se reintegra \
                en el bruto (línea de retribución en especie).",
            _ => return None,
        },
        "TITRES_RESTAURANT_EXCEDENT" => match lang {
            "en" => "The employer share of {patronal} per voucher exceeds the exemption limit of {limite}: \
                the excess fraction is added back to the social contribution base (service-public \
                F21059). Added to gross pay, it is deducted from net pay since it was provided in \
                vouchers. It also enters taxable net pay: its tax treatment has not been checked, it \
                follows here that of contributions.",
            "de" => "Der Arbeitgeberanteil von {patronal} je Gutschein überschreitet die Befreiungsgrenze \
                von {limite}: der übersteigende Teil wird der Beitragsbemessungsgrundlage zugerechnet \
                (service-public F21059). Dem Brutto zugerechnet, wird er vom Netto einbehalten, da er in \
                Gutscheinen geleistet wurde. Er geht auch in das steuerpflichtige Netto ein: seine \
                steuerliche Behandlung wurde nicht geprüft, sie folgt hier der der Beiträge.",
            "nl" => "Het werkgeversdeel van {patronal} per cheque overschrijdt de vrijstellingsgrens van \
                {limite}: het meerdere wordt bij de grondslag van de sociale bijdragen gevoegd \
                (service-public F21059). Bij het bruto opgeteld, wordt het op het netto ingehouden omdat \
                het in cheques is verstrekt. Het telt ook mee in het belastbare netto: de fiscale \
                behandeling is niet nagelezen en volgt hier die van de bijdragen.",
            "it" => "La quota datoriale di {patronal} per buono supera il limite di esenzione di {limite}: \
                la frazione eccedente è reintegrata nella base dei contributi sociali (service-public \
                F21059). Aggiunta al lordo, è trattenuta sul netto perché fornita in buoni. Entra anche \
                nel netto imponibile: il regime fiscale non è stato verificato, segue qui quello dei contributi.",
            "es" => "La parte empresarial de {patronal} por vale supera el límite de exención de {limite}: \
                la fracción excedente se reintegra en la base de cotización (service-public F21059). \
                Sumada al bruto, se descuenta del neto porque se entregó en vales. También entra en el \
                neto imponible: su régimen fiscal no se ha verificado, sigue aquí el de las cotizaciones.",
            _ => return None,
        },
        // Versement santé — placeholders {ref} {am} {quotite} {montant}
        "VERSEMENT_SANTE" => match lang {
            "en" => "Health payment for a fixed-term or temporary employee exempted from the company health plan (cover of less than 3 months): \
                legal flat amount {ref} €{am} × {quotite} (contract hours ÷ legal working time) × 125 % = {montant} €. \
                This is the minimum: if the employer's monthly contribution for the category is higher, it replaces the flat amount. \
                Exempt from contributions (responsible contract), subject to CSG/CRDS without allowance and to the forfait social from 11 employees, \
                added to taxable net pay (MSA reading, not checked in the BOFiP).",
            "de" => "Gesundheitszuschuss für einen befristet oder als Leiharbeitnehmer Beschäftigten, der von der Firmenkrankenversicherung befreit ist (Deckung unter 3 Monaten): \
                gesetzlicher Pauschbetrag {ref} €{am} × {quotite} (Vertragsstunden ÷ gesetzliche Arbeitszeit) × 125 % = {montant} €. \
                Das ist das Minimum: Ist der monatliche Arbeitgeberbeitrag der Kategorie höher, ersetzt er den Pauschbetrag. \
                Beitragsfrei (verantwortlicher Vertrag), CSG/CRDS ohne Abschlag und Forfait social ab 11 Beschäftigten, \
                dem steuerpflichtigen Netto zugerechnet (Lesart der MSA, im BOFiP nicht geprüft).",
            "nl" => "Zorgvergoeding voor een werknemer met tijdelijk contract of uitzendwerk die is vrijgesteld van de bedrijfsziektekostenverzekering (dekking korter dan 3 maanden): \
                wettelijk forfait {ref} €{am} × {quotite} (contracturen ÷ wettelijke arbeidsduur) × 125 % = {montant} €. \
                Dit is het minimum: is de maandelijkse werkgeversbijdrage van de categorie hoger, dan vervangt die het forfait. \
                Vrij van premies (verantwoordelijk contract), onderworpen aan CSG/CRDS zonder aftrek en aan het forfait social vanaf 11 werknemers, \
                bij het belastbaar netto geteld (lezing van de MSA, niet nagelezen in de BOFiP).",
            "it" => "Contributo sanitario per un dipendente a termine o in somministrazione esonerato dalla mutua aziendale (copertura inferiore a 3 mesi): \
                forfait legale {ref} €{am} × {quotite} (ore del contratto ÷ durata legale) × 125 % = {montant} €. \
                È il minimo: se il contributo datoriale mensile della categoria è più alto, sostituisce il forfait. \
                Esente da contributi (contratto responsabile), soggetto a CSG/CRDS senza abbattimento e al forfait social da 11 dipendenti, \
                aggiunto al netto imponibile (lettura della MSA, non verificata nel BOFiP).",
            "es" => "Pago de salud para un trabajador temporal o de puesta a disposición dispensado de la mutua de empresa (cobertura inferior a 3 meses): \
                forfait legal {ref} €{am} × {quotite} (horas del contrato ÷ jornada legal) × 125 % = {montant} €. \
                Es el mínimo: si la contribución empresarial mensual de la categoría es mayor, sustituye al forfait. \
                Exento de cotizaciones (contrato responsable), sujeto a CSG/CRDS sin reducción y al forfait social desde 11 trabajadores, \
                añadido al neto imponible (lectura de la MSA, no verificada en el BOFiP).",
            _ => return None,
        },
        "VERSEMENT_SANTE_AM" => match lang {
            "en" => " (Alsace-Moselle local scheme)",
            "de" => " (Lokalregime Elsass-Mosel)",
            "nl" => " (lokaal stelsel Elzas-Moezel)",
            "it" => " (regime locale Alsazia-Mosella)",
            "es" => " (régimen local de Alsacia-Mosela)",
            _ => return None,
        },
        "CSG_ASSIETTE_VS" => match lang {
            "en" => " + {vs} € of health payment (no allowance)",
            "de" => " + {vs} € Gesundheitszuschuss (ohne Abschlag)",
            "nl" => " + {vs} € zorgvergoeding (zonder aftrek)",
            "it" => " + {vs} € di contributo sanitario (senza abbattimento)",
            "es" => " + {vs} € de pago de salud (sin reducción)",
            _ => return None,
        },
        "TRANSPORT_PUBLIC" => match lang {
            "en" => "Mandatory reimbursement of 50 % of the public transport pass (C. trav. art. L3261-2 and \
                R3261-1), at the 2nd-class fare and on the shortest route (R3261-3): 50 % of {prix}. \
                Exempt from income tax (service-public F19846), paid net, outside gross pay. Its \
                exemption from contributions and CSG has not been checked (BOSS): it is assumed here.",
            "de" => "Pflichterstattung von 50 % der ÖPNV-Zeitkarte (C. trav. Art. L3261-2 und R3261-1), zum \
                Tarif der 2. Klasse und auf der kürzesten Strecke (R3261-3): 50 % von {prix}. \
                Einkommensteuerfrei (service-public F19846), netto gezahlt, außerhalb des Bruttos. Die \
                Befreiung von Beiträgen und CSG wurde nicht geprüft (BOSS): sie wird hier angenommen.",
            "nl" => "Verplichte vergoeding van 50 % van het openbaar-vervoerabonnement (C. trav. art. L3261-2 \
                en R3261-1), tegen het tarief 2e klas en over de kortste route (R3261-3): 50 % van \
                {prix}. Vrij van inkomstenbelasting (service-public F19846), netto betaald, buiten het \
                bruto. De vrijstelling van bijdragen en CSG is niet nagelezen (BOSS): ze wordt hier verondersteld.",
            "it" => "Rimborso obbligatorio del 50 % dell'abbonamento ai trasporti pubblici (C. trav. art. \
                L3261-2 e R3261-1), alla tariffa di 2a classe e sul tragitto più breve (R3261-3): 50 % \
                di {prix}. Esente da imposta sul reddito (service-public F19846), pagato al netto, fuori \
                dal lordo. L'esenzione da contributi e CSG non è stata verificata (BOSS): qui è presunta.",
            "es" => "Reembolso obligatorio del 50 % del abono de transporte público (C. trav. art. L3261-2 y \
                R3261-1), a la tarifa de 2.ª clase y por el trayecto más corto (R3261-3): 50 % de \
                {prix}. Exento del impuesto sobre la renta (service-public F19846), pagado en neto, fuera \
                del bruto. Su exención de cotizaciones y de la CSG no se ha verificado (BOSS): aquí se supone.",
            _ => return None,
        },
        "TRANSPORT_PUBLIC_MI_TEMPS" => match lang {
            "en" => "Less than half-time: reimbursement in proportion to the hours worked compared with a \
                half-time, {etp} % / 50 % (F19846), i.e. {total}.",
            "de" => "Weniger als Halbzeit: Erstattung im Verhältnis der gearbeiteten Stunden zu einer \
                Halbzeitstelle, {etp} % / 50 % (F19846), also {total}.",
            "nl" => "Minder dan halftijds: vergoeding naar verhouding van de gewerkte uren ten opzichte van \
                een halftijdse baan, {etp} % / 50 % (F19846), dus {total}.",
            "it" => "Meno di un part-time al 50 %: rimborso in proporzione alle ore lavorate rispetto a un \
                mezzo tempo, {etp} % / 50 % (F19846), cioè {total}.",
            "es" => "Menos de media jornada: reembolso en proporción a las horas trabajadas respecto de una \
                media jornada, {etp} % / 50 % (F19846), es decir {total}.",
            _ => return None,
        },
        "PENSION_ALIMENTAIRE" => match lang {
            "en" => "Maintenance recovered from the salary: it may be taken from the whole pay and is charged \
                first to the non-seizable fraction, then to the seizable fraction (C. trav. art. L3252-5), \
                leaving the employee {rsa}, the RSA for a single person (art. R3252-5). This month: {p1} \
                from the non-seizable fraction ({insaisissable}), {p2} from the seizable fraction ({quotite}).",
            "de" => "Unterhalt, aus dem Lohn eingezogen: er kann auf den gesamten Lohn zugreifen und wird \
                zuerst auf den unpfändbaren, dann auf den pfändbaren Teil angerechnet (C. trav. Art. \
                L3252-5), wobei dem Arbeitnehmer {rsa} bleiben, das RSA einer alleinstehenden Person (Art. \
                R3252-5). Diesen Monat: {p1} aus dem unpfändbaren Teil ({insaisissable}), {p2} aus dem \
                pfändbaren Teil ({quotite}).",
            "nl" => "Alimentatie, op het loon verhaald: ze mag op het hele loon worden genomen en gaat eerst \
                af van het niet-vatbare deel, daarna van het vatbare deel (C. trav. art. L3252-5), waarbij \
                de werknemer {rsa} houdt, het RSA voor een alleenstaande (art. R3252-5). Deze maand: {p1} \
                uit het niet-vatbare deel ({insaisissable}), {p2} uit het vatbare deel ({quotite}).",
            "it" => "Mantenimento recuperato sullo stipendio: può gravare sull'intera retribuzione e si imputa \
                prima sulla quota impignorabile, poi su quella pignorabile (C. trav. art. L3252-5), \
                lasciando al dipendente {rsa}, l'RSA di una persona sola (art. R3252-5). Questo mese: {p1} \
                sulla quota impignorabile ({insaisissable}), {p2} sulla quota pignorabile ({quotite}).",
            "es" => "Pensión alimenticia cobrada sobre el salario: puede recaer sobre toda la retribución y se \
                imputa primero a la fracción inembargable y luego a la embargable (C. trav. art. L3252-5), \
                dejando al trabajador {rsa}, el RSA de una persona sola (art. R3252-5). Este mes: {p1} de \
                la fracción inembargable ({insaisissable}), {p2} de la fracción embargable ({quotite}).",
            _ => return None,
        },
        "PENSION_ALIMENTAIRE_RESTE" => match lang {
            "en" => "{reste} not recovered this month.",
            "de" => "{reste} in diesem Monat nicht eingezogen.",
            "nl" => "{reste} deze maand niet verhaald.",
            "it" => "{reste} non recuperati questo mese.",
            "es" => "{reste} no cobrados este mes.",
            _ => return None,
        },
        "SAISIE_SALAIRE" => match lang {
            "en" => "The seizable part is computed on pay net of contributions and of income tax withheld \
                at source, excluding expense reimbursements (C. trav. art. L3252-3): {base} this month. \
                Annual scale of article R3252-2 (decree no. 2025-1299), thresholds raised by \
                {majoration} for {personnes} dependant(s) (art. R3252-3), then brought down to the \
                month: {quotite} seizable. The employee keeps in all cases {rsa}, the RSA for a single \
                person (art. R3252-5). The scale applies in principle to the pay of the last twelve \
                months (service-public F115): a single month takes a twelfth of it.",
            "de" => "Der pfändbare Teil wird auf den Lohn nach Beiträgen und nach der Quellensteuer berechnet, \
                ohne Kostenerstattungen (C. trav. Art. L3252-3): {base} in diesem Monat. Jahrestabelle \
                des Artikels R3252-2 (Dekret Nr. 2025-1299), Schwellen um {majoration} für {personnes} \
                unterhaltsberechtigte Person(en) erhöht (Art. R3252-3), dann auf den Monat umgerechnet: \
                {quotite} pfändbar. Dem Arbeitnehmer bleiben in jedem Fall {rsa}, das RSA einer \
                alleinstehenden Person (Art. R3252-5). Die Tabelle gilt grundsätzlich für die Löhne der \
                letzten zwölf Monate (service-public F115): ein einzelner Monat nimmt ein Zwölftel.",
            "nl" => "Het vatbare deel wordt berekend op het loon na bijdragen en na de bronheffing, zonder \
                kostenvergoedingen (C. trav. art. L3252-3): {base} deze maand. Jaarschaal van artikel \
                R3252-2 (decreet nr. 2025-1299), drempels verhoogd met {majoration} voor {personnes} \
                persoon/personen ten laste (art. R3252-3), daarna naar de maand omgerekend: {quotite} \
                vatbaar. De werknemer houdt in elk geval {rsa}, het RSA voor een alleenstaande (art. \
                R3252-5). De schaal geldt in principe voor het loon van de laatste twaalf maanden \
                (service-public F115): een losse maand neemt er een twaalfde van.",
            "it" => "La quota pignorabile si calcola sulla retribuzione al netto dei contributi e \
                dell'imposta trattenuta alla fonte, esclusi i rimborsi spese (C. trav. art. L3252-3): \
                {base} questo mese. Tabella annua dell'articolo R3252-2 (decreto n. 2025-1299), soglie \
                aumentate di {majoration} per {personnes} persona/e a carico (art. R3252-3), poi \
                ricondotte al mese: {quotite} pignorabili. Il dipendente conserva in ogni caso {rsa}, \
                l'RSA di una persona sola (art. R3252-5). La tabella riguarda in linea di principio le \
                retribuzioni degli ultimi dodici mesi (service-public F115): un mese isolato ne prende \
                un dodicesimo.",
            "es" => "La parte embargable se calcula sobre la retribución neta de cotizaciones y del impuesto \
                retenido en origen, sin los reembolsos de gastos (C. trav. art. L3252-3): {base} este \
                mes. Baremo anual del artículo R3252-2 (decreto n.º 2025-1299), umbrales aumentados en \
                {majoration} por {personnes} persona(s) a cargo (art. R3252-3) y luego llevados al mes: \
                {quotite} embargables. El trabajador conserva en todo caso {rsa}, el RSA de una persona \
                sola (art. R3252-5). El baremo se aplica en principio a los salarios de los últimos doce \
                meses (service-public F115): un mes aislado toma una doceava parte.",
            _ => return None,
        },
        "SAISIE_SALAIRE_APRES_PENSION" => match lang {
            "en" => "The maintenance payment has already taken {p2} of it.",
            "de" => "Der Unterhalt hat davon bereits {p2} genommen.",
            "nl" => "De alimentatie heeft daar al {p2} van genomen.",
            "it" => "Il mantenimento ne ha già preso {p2}.",
            "es" => "La pensión alimenticia ya ha tomado {p2}.",
            _ => return None,
        },
        "SAISIE_SALAIRE_SOLDE" => match lang {
            "en" => "Limited to the remaining debt, {creance}.",
            "de" => "Auf die Restschuld begrenzt, {creance}.",
            "nl" => "Beperkt tot de resterende schuld, {creance}.",
            "it" => "Limitata al debito residuo, {creance}.",
            "es" => "Limitada a la deuda pendiente, {creance}.",
            _ => return None,
        },
        "SAISIE_SANS_BAREME" => match lang {
            "en" => "No garnishment scale, or no RSA amount, is built in for this date: the simulator covers \
                the 2026 scale and the RSA known since 01/04/2026. Amount left at 0 rather than invented.",
            "de" => "Für dieses Datum ist keine Pfändungstabelle oder kein RSA-Betrag hinterlegt: der \
                Simulator deckt die Tabelle 2026 und das seit dem 01.04.2026 bekannte RSA ab. Betrag \
                bleibt bei 0, statt erfunden zu werden.",
            "nl" => "Voor deze datum is geen beslagschaal of geen RSA-bedrag opgenomen: de simulator dekt de \
                schaal 2026 en het RSA dat sinds 01/04/2026 bekend is. Bedrag op 0 gelaten in plaats van verzonnen.",
            "it" => "Nessuna tabella di pignoramento, o nessun importo dell'RSA, è integrata per questa data: \
                il simulatore copre la tabella 2026 e l'RSA noto dal 01/04/2026. Importo lasciato a 0 \
                anziché inventato.",
            "es" => "No hay baremo de embargo, ni importe del RSA, integrado para esta fecha: el simulador \
                cubre el baremo de 2026 y el RSA conocido desde el 01/04/2026. Importe dejado en 0 en \
                lugar de inventado.",
            _ => return None,
        },
        "ACOMPTE" => match lang {
            "en" => "Advance already paid during the month, deducted from the net still to be paid. A \
                monthly-paid employee is entitled to it on request, for a fortnight, up to half of the \
                monthly pay (C. trav. art. L3242-1; service-public F2308).",
            "de" => "Bereits im Monat gezahlter Abschlag, vom noch zu zahlenden Netto abgezogen. Der \
                Monatslohnempfänger hat auf Antrag Anspruch darauf, für einen halben Monat, bis zur \
                Hälfte des Monatslohns (C. trav. Art. L3242-1; service-public F2308).",
            "nl" => "In de maand al betaald voorschot, afgetrokken van het nog te betalen netto. De \
                werknemer met maandloon heeft er op verzoek recht op, voor een halve maand, tot de helft \
                van het maandloon (C. trav. art. L3242-1; service-public F2308).",
            "it" => "Acconto già versato nel mese, dedotto dal netto ancora da pagare. Il dipendente mensilizzato \
                vi ha diritto su richiesta, per una quindicina, fino alla metà della retribuzione mensile \
                (C. trav. art. L3242-1; service-public F2308).",
            "es" => "Anticipo ya pagado en el mes, deducido del neto que queda por pagar. El trabajador \
                mensualizado tiene derecho a él a petición, por una quincena, hasta la mitad de la \
                retribución mensual (C. trav. art. L3242-1; service-public F2308).",
            _ => return None,
        },
        "ACOMPTE_AU_DELA" => match lang {
            "en" => "Here it exceeds half of the month's net after tax ({moitie}): beyond that it is no \
                longer the statutory advance, the employer may refuse it (F2308).",
            "de" => "Hier übersteigt er die Hälfte des Monatsnettos nach Steuern ({moitie}): darüber hinaus \
                ist es kein gesetzlicher Abschlag mehr, der Arbeitgeber kann ihn verweigern (F2308).",
            "nl" => "Hier overschrijdt het de helft van het netto van de maand na belasting ({moitie}): \
                daarboven is het geen wettelijk voorschot meer, de werkgever mag het weigeren (F2308).",
            "it" => "Qui supera la metà del netto del mese dopo le imposte ({moitie}): oltre, non è più \
                l'acconto dovuto per legge, il datore può rifiutarlo (F2308).",
            "es" => "Aquí supera la mitad del neto del mes después de impuestos ({moitie}): más allá, ya no \
                es el anticipo legal, el empleador puede negarlo (F2308).",
            _ => return None,
        },
        "ACOMPTE_NEGATIF" => match lang {
            "en" => "It exceeds the remaining net ({reste}): net paid is negative, it is an overpayment.",
            "de" => "Er übersteigt das verbleibende Netto ({reste}): das ausgezahlte Netto ist negativ, es \
                ist eine Überzahlung.",
            "nl" => "Het overschrijdt het resterende netto ({reste}): het betaalde netto is negatief, het is \
                een te veel betaald bedrag.",
            "it" => "Supera il netto residuo ({reste}): il netto pagato è negativo, è un pagamento in eccesso.",
            "es" => "Supera el neto restante ({reste}): el neto pagado es negativo, es un pago en exceso.",
            _ => return None,
        },
        "IDCC16_FRAIS" => match lang {
            "en" => "Flat-rate allowance of the road transport collective agreement (IDCC 0016), \
                due for: {condition} ({article} of the protocol of 30/04/1974). {n} × {u} € = \
                {montant} €. It is a reimbursement of business expenses, not a wage: excluded from \
                contributions and CSG within the flat-rate limits of the order of 4/09/2025 (of 20/12/2002 before 7/09/2025), exempt \
                from income tax (CGI art. 81, 1°). It is paid net, after the net pay of the salary, \
                without affecting taxable net pay.",
            "de" => "Pauschale Zulage des Tarifvertrags Straßentransport (IDCC 0016), geschuldet für: \
                {condition} ({article} des Protokolls vom 30.04.1974). {n} × {u} € = {montant} €. \
                Es ist eine Erstattung beruflicher Kosten, kein Lohn: beitrags- und CSG-frei im \
                Rahmen der Pauschalen des Erlasses vom 4.09.2025 (vor dem 7.09.2025: vom 20.12.2002), einkommensteuerfrei (CGI Art. 81, \
                1°). Sie wird netto nach dem Nettolohn gezahlt, ohne das steuerpflichtige Netto zu \
                berühren.",
            "nl" => "Forfaitaire vergoeding uit de cao wegvervoer (IDCC 0016), verschuldigd voor: \
                {condition} ({article} van het protocol van 30/04/1974). {n} × {u} € = {montant} €. \
                Het is een terugbetaling van beroepskosten, geen loon: vrij van bijdragen en CSG \
                binnen de forfaits van het besluit van 4/09/2025 (vóór 7/09/2025: van 20/12/2002), vrij van inkomstenbelasting (CGI \
                art. 81, 1°). Ze wordt netto betaald, na het nettoloon, zonder het belastbare netto \
                te raken.",
            "it" => "Indennità forfettaria del contratto collettivo dei trasporti su strada (IDCC 0016), \
                dovuta per: {condition} ({article} del protocollo del 30/04/1974). {n} × {u} € = \
                {montant} €. È un rimborso di spese professionali, non una retribuzione: esente da \
                contributi e CSG entro i forfait del decreto del 4/09/2025 (prima del 7/09/2025: del 20/12/2002), esente da imposta sul \
                reddito (CGI art. 81, 1°). È versata al netto, dopo il netto in busta, senza toccare \
                il netto imponibile.",
            "es" => "Dieta a tanto alzado del convenio colectivo del transporte por carretera (IDCC \
                0016), debida por: {condition} ({article} del protocolo del 30/04/1974). {n} × {u} € = \
                {montant} €. Es un reembolso de gastos profesionales, no un salario: exento de \
                cotizaciones y CSG dentro de los límites de la orden del 4/09/2025 (antes del 7/09/2025: del 20/12/2002), exento del \
                impuesto sobre la renta (CGI art. 81, 1°). Se abona en neto, tras el neto del \
                salario, sin afectar al neto imponible.",
            _ => return None,
        },
        "IDCC16_FRAIS_SANS_BAREME" => match lang {
            "en" => "Flat-rate allowance of the road transport collective agreement (IDCC 0016), \
                due for: {condition} ({article} of the protocol of 30/04/1974). No scale is \
                integrated for this date: the simulator covers the amounts in force since \
                01/12/2022. Amount left at 0 rather than invented.",
            "de" => "Pauschale Zulage des Tarifvertrags Straßentransport (IDCC 0016), geschuldet für: \
                {condition} ({article} des Protokolls vom 30.04.1974). Für dieses Datum ist kein \
                Tarif hinterlegt: der Simulator deckt die seit dem 01.12.2022 geltenden Beträge ab. \
                Betrag bei 0 belassen statt erfunden.",
            "nl" => "Forfaitaire vergoeding uit de cao wegvervoer (IDCC 0016), verschuldigd voor: \
                {condition} ({article} van het protocol van 30/04/1974). Voor deze datum is geen \
                barema opgenomen: de simulator dekt de bedragen sinds 01/12/2022. Bedrag op 0 \
                gelaten in plaats van verzonnen.",
            "it" => "Indennità forfettaria del contratto collettivo dei trasporti su strada (IDCC 0016), \
                dovuta per: {condition} ({article} del protocollo del 30/04/1974). Nessuna tabella \
                integrata per questa data: il simulatore copre gli importi in vigore dal 01/12/2022. \
                Importo lasciato a 0 anziché inventato.",
            "es" => "Dieta a tanto alzado del convenio colectivo del transporte por carretera (IDCC \
                0016), debida por: {condition} ({article} del protocolo del 30/04/1974). No hay \
                baremo integrado para esta fecha: el simulador cubre los importes vigentes desde el \
                01/12/2022. Importe dejado en 0 en lugar de inventado.",
            _ => return None,
        },
        "IDCC16_REPAS_UNIQUE_COND" => match lang {
            "en" => "travel within the trucking zone around Paris",
            "de" => "Fahrten in der Rollfuhrzone um Paris",
            "nl" => "verplaatsingen in de vrachtzone rond Parijs",
            "it" => "spostamenti nella zona di trasporto intorno a Parigi",
            "es" => "desplazamientos en la zona de acarreo alrededor de París",
            _ => return None,
        },
        "IDCC16_REPAS_UNIQUE_NUIT_COND" => match lang {
            "en" => "a shift with at least 4 hours of actual work between 10 pm and 7 am",
            "de" => "ein Dienst mit mindestens 4 Stunden effektiver Arbeit zwischen 22 und 7 Uhr",
            "nl" => "een dienst met minstens 4 uur effectief werk tussen 22 en 7 uur",
            "it" => "un servizio con almeno 4 ore di lavoro effettivo tra le 22 e le 7",
            "es" => "un servicio con al menos 4 horas de trabajo efectivo entre las 22 h y las 7 h",
            _ => return None,
        },
        "IDCC16_INDEMNITE_SPECIALE_COND" => match lang {
            "en" => "a working span fully covering 11 am-2:30 pm or 6:30-10 pm without a break of at least 1 hour",
            "de" => "eine Arbeitsspanne, die 11-14:30 Uhr oder 18:30-22 Uhr ganz abdeckt, ohne Pause von mindestens 1 Stunde",
            "nl" => "een amplitude die 11-14.30 uur of 18.30-22 uur volledig dekt zonder pauze van minstens 1 uur",
            "it" => "un'ampiezza che copre interamente 11-14.30 o 18.30-22 senza pausa di almeno 1 ora",
            "es" => "una amplitud que cubre por completo 11 h-14.30 h o 18.30 h-22 h sin pausa de al menos 1 hora",
            _ => return None,
        },
        "IDCC16_CASSE_CROUTE_COND" => match lang {
            "en" => "starting the shift before 5 am because of travel",
            "de" => "Dienstbeginn vor 5 Uhr wegen einer Fahrt",
            "nl" => "aanvang van de dienst vóór 5 uur wegens een verplaatsing",
            "it" => "inizio del servizio prima delle 5 a causa di uno spostamento",
            "es" => "inicio del servicio antes de las 5 h por un desplazamiento",
            _ => return None,
        },
        "AN_REPAS" => match lang {
            "en" => "Meals provided by the employer, valued at the flat rate per meal of the order of 25/02/2025 (one day = two meals), less the employee's contribution. In a staff canteen or company restaurant, the benefit is disregarded if the employee pays at least half the flat rate.",
            "de" => "Vom Arbeitgeber gestellte Mahlzeiten, bewertet mit dem Pauschalbetrag je Mahlzeit des Erlasses vom 25.02.2025 (ein Tag = zwei Mahlzeiten), abzüglich der Zuzahlung des Beschäftigten. In einer Kantine oder einem Betriebsrestaurant bleibt der Vorteil außer Ansatz, wenn der Beschäftigte mindestens die Hälfte der Pauschale zahlt.",
            "nl" => "Maaltijden verstrekt door de werkgever, gewaardeerd tegen het forfait per maaltijd van het besluit van 25/02/2025 (een dag = twee maaltijden), min de bijdrage van de werknemer. In een bedrijfskantine of bedrijfsrestaurant wordt het voordeel verwaarloosd als de werknemer minstens de helft van het forfait betaalt.",
            "it" => "Pasti forniti dal datore di lavoro, valutati al forfait per pasto del decreto del 25/02/2025 (una giornata = due pasti), dedotta la partecipazione del dipendente. In mensa o ristorante aziendale il beneficio è trascurato se il dipendente paga almeno la metà del forfait.",
            "es" => "Comidas facilitadas por el empleador, valoradas al tanto alzado por comida de la orden del 25/02/2025 (un día = dos comidas), menos la aportación del trabajador. En comedor o restaurante de empresa, la retribución se desprecia si el trabajador paga al menos la mitad del tanto alzado.",
            _ => return None,
        },
        "AN_LOGEMENT" => match lang {
            "en" => "Housing provided by the employer. Monthly flat rate according to gross pay excluding benefits (8 brackets expressed as a fraction of the social security ceiling) and the number of main rooms, water, gas, electricity, heating and garage included; beyond one room, the amount applies per room. Otherwise, rental value and actual ancillary costs. Employee contribution deducted.",
            "de" => "Vom Arbeitgeber gestellte Wohnung. Monatliche Pauschale nach dem Bruttolohn ohne Sachbezüge (8 Stufen als Bruchteil der Beitragsbemessungsgrenze) und der Zahl der Haupträume, Wasser, Gas, Strom, Heizung und Garage inbegriffen; ab zwei Räumen gilt der Betrag je Raum. Andernfalls Mietwert und tatsächliche Nebenkosten. Zuzahlung des Beschäftigten abgezogen.",
            "nl" => "Huisvesting verstrekt door de werkgever. Maandelijks forfait volgens het brutoloon zonder voordelen (8 schijven uitgedrukt als fractie van het socialezekerheidsplafond) en het aantal hoofdvertrekken, water, gas, elektriciteit, verwarming en garage inbegrepen; boven één vertrek geldt het bedrag per vertrek. Anders huurwaarde en werkelijke bijkomende kosten. Bijdrage van de werknemer afgetrokken.",
            "it" => "Alloggio fornito dal datore di lavoro. Forfait mensile secondo la retribuzione lorda esclusi i benefit (8 fasce espresse come frazione del massimale di previdenza sociale) e il numero di vani principali, acqua, gas, elettricità, riscaldamento e garage compresi; oltre un vano l'importo vale per vano. In alternativa, valore locativo e accessori reali. Partecipazione del dipendente dedotta.",
            "es" => "Vivienda facilitada por el empleador. Tanto alzado mensual según la remuneración bruta sin retribuciones en especie (8 tramos expresados como fracción del tope de la seguridad social) y el número de habitaciones principales, agua, gas, electricidad, calefacción y garaje incluidos; a partir de dos habitaciones el importe se aplica por habitación. Si no, valor de alquiler y gastos accesorios reales. Aportación del trabajador deducida.",
            _ => return None,
        },
        "AN_VEHICULE" => match lang {
            "en" => "Vehicle used privately. Annual flat rate, taken monthly: purchased vehicle, 15 % of the purchase cost incl. VAT (10 % over 5 years), 20 % (15 %) fuel included; leased vehicle, 50 % of the total annual cost, 67 % fuel included. Vehicles provided before 01/02/2025: 9 % (6 %), 12 % (9 %); lease 30 %, 40 %. Fully electric vehicle: capped 70 % allowance if provided between 01/02/2025 and 31/12/2027 and meeting the eco-score, capped 50 % if provided between 01/01/2020 and 31/01/2025; charging electricity is not counted. Employee contribution deducted.",
            "de" => "Privat genutztes Fahrzeug. Jahrespauschale, monatlich angesetzt: gekauftes Fahrzeug 15 % der Anschaffungskosten inkl. MwSt. (10 % über 5 Jahre), 20 % (15 %) mit Kraftstoff; geleastes Fahrzeug 50 % der jährlichen Gesamtkosten, 67 % mit Kraftstoff. Vor dem 01.02.2025 überlassene Fahrzeuge: 9 % (6 %), 12 % (9 %); Leasing 30 %, 40 %. Reines Elektrofahrzeug: gedeckelter Abschlag von 70 % bei Überlassung zwischen 01.02.2025 und 31.12.2027 und erfülltem Öko-Score, gedeckelte 50 % bei Überlassung zwischen 01.01.2020 und 31.01.2025; Ladestrom wird nicht angesetzt. Zuzahlung des Beschäftigten abgezogen.",
            "nl" => "Voertuig voor privégebruik. Jaarlijks forfait, per maand genomen: gekocht voertuig 15 % van de aankoopprijs incl. btw (10 % boven 5 jaar), 20 % (15 %) met brandstof; geleasd voertuig 50 % van de totale jaarkosten, 67 % met brandstof. Voertuigen ter beschikking gesteld vóór 01/02/2025: 9 % (6 %), 12 % (9 %); lease 30 %, 40 %. Volledig elektrisch voertuig: begrensde aftrek van 70 % bij terbeschikkingstelling tussen 01/02/2025 en 31/12/2027 met eco-score, begrensde 50 % tussen 01/01/2020 en 31/01/2025; laadstroom telt niet mee. Bijdrage van de werknemer afgetrokken.",
            "it" => "Veicolo usato a titolo privato. Forfait annuo, preso per dodicesimi: veicolo acquistato 15 % del costo d'acquisto IVA inclusa (10 % oltre 5 anni), 20 % (15 %) carburante compreso; veicolo a noleggio 50 % del costo globale annuo, 67 % carburante compreso. Veicoli messi a disposizione prima del 01/02/2025: 9 % (6 %), 12 % (9 %); noleggio 30 %, 40 %. Veicolo 100 % elettrico: abbattimento del 70 % con massimale se messo a disposizione tra il 01/02/2025 e il 31/12/2027 con eco-score, 50 % con massimale tra il 01/01/2020 e il 31/01/2025; l'elettricità di ricarica non è conteggiata. Partecipazione del dipendente dedotta.",
            "es" => "Vehículo de uso privado. Tanto alzado anual, por dozavas partes: vehículo comprado, 15 % del coste de compra IVA incluido (10 % con más de 5 años), 20 % (15 %) con carburante; vehículo alquilado, 50 % del coste global anual, 67 % con carburante. Vehículos puestos a disposición antes del 01/02/2025: 9 % (6 %), 12 % (9 %); alquiler 30 %, 40 %. Vehículo 100 % eléctrico: reducción del 70 % con tope si se puso a disposición entre el 01/02/2025 y el 31/12/2027 y cumple la ecopuntuación, 50 % con tope entre el 01/01/2020 y el 31/01/2025; la electricidad de recarga no se computa. Aportación del trabajador deducida.",
            _ => return None,
        },
        "AN_NTIC" => match lang {
            "en" => "Digital tools (computer, phone, subscription) used privately: 10 % of the purchase cost incl. VAT or of the annual subscription incl. VAT, taken monthly. Employee contribution deducted. Strictly professional use is not a benefit.",
            "de" => "Digitale Geräte (Computer, Telefon, Abonnement) zur privaten Nutzung: 10 % der Anschaffungskosten oder des Jahresabonnements inkl. MwSt., monatlich angesetzt. Zuzahlung des Beschäftigten abgezogen. Rein berufliche Nutzung ist kein Vorteil.",
            "nl" => "Digitale middelen (computer, telefoon, abonnement) voor privégebruik: 10 % van de aankoopprijs of het jaarabonnement incl. btw, per maand genomen. Bijdrage van de werknemer afgetrokken. Strikt beroepsmatig gebruik is geen voordeel.",
            "it" => "Strumenti digitali (computer, telefono, abbonamento) usati a titolo privato: 10 % del costo d'acquisto o dell'abbonamento annuo IVA inclusa, per dodicesimi. Partecipazione del dipendente dedotta. Un uso strettamente professionale non è un beneficio.",
            "es" => "Herramientas digitales (ordenador, teléfono, suscripción) de uso privado: 10 % del coste de compra o de la suscripción anual IVA incluido, por dozavas partes. Aportación del trabajador deducida. Un uso estrictamente profesional no es retribución.",
            _ => return None,
        },
        "AN_AUTRE" => match lang {
            "en" => "Goods or services provided free or at a reduced price, outside the flat-rate scales: valued at their actual value, less the employee's contribution.",
            "de" => "Unentgeltlich oder verbilligt überlassene Waren oder Dienstleistungen außerhalb der Pauschalen: mit ihrem tatsächlichen Wert bewertet, abzüglich der Zuzahlung des Beschäftigten.",
            "nl" => "Goederen of diensten gratis of tegen verlaagde prijs verstrekt, buiten de forfaits: gewaardeerd tegen hun werkelijke waarde, min de bijdrage van de werknemer.",
            "it" => "Beni o servizi forniti gratuitamente o a prezzo ridotto, fuori dai forfait: valutati al loro valore reale, dedotta la partecipazione del dipendente.",
            "es" => "Bienes o servicios facilitados gratis o a precio reducido, fuera de los baremos: valorados por su valor real, menos la aportación del trabajador.",
            _ => return None,
        },
        "AN_SANS_BAREME" => match lang {
            "en" => "No scale is integrated for this date: the simulator covers the flat rates in force since 2025. Amount left at 0 rather than invented.",
            "de" => "Für dieses Datum ist kein Tarif hinterlegt: der Simulator deckt die seit 2025 geltenden Pauschalen ab. Betrag bei 0 belassen statt erfunden.",
            "nl" => "Voor deze datum is geen barema opgenomen: de simulator dekt de forfaits sinds 2025. Bedrag op 0 gelaten in plaats van verzonnen.",
            "it" => "Nessuna tabella integrata per questa data: il simulatore copre i forfait in vigore dal 2025. Importo lasciato a 0 anziché inventato.",
            "es" => "No hay baremo integrado para esta fecha: el simulador cubre los tantos alzados vigentes desde 2025. Importe dejado en 0 en lugar de inventado.",
            _ => return None,
        },
        "AN_REPAS_NEGLIGE" => match lang {
            "en" => "Here, the contribution reaches half the flat rate: the benefit is disregarded.",
            "de" => "Hier erreicht die Zuzahlung die Hälfte der Pauschale: der Vorteil bleibt außer Ansatz.",
            "nl" => "Hier bereikt de bijdrage de helft van het forfait: het voordeel wordt verwaarloosd.",
            "it" => "Qui la partecipazione raggiunge la metà del forfait: il beneficio è trascurato.",
            "es" => "Aquí la aportación alcanza la mitad del tanto alzado: la retribución se desprecia.",
            _ => return None,
        },
        "AIDE_POSTE_EA" => match lang {
            "en" => "The employment support grant is State financial aid, paid to the employer by \
                the Agency for Services and Payment (ASP), for employing a disabled worker in an \
                adapted enterprise. Annual lump sum per full-time equivalent, paid monthly and \
                prorated to working time. Amount depends on the worker's age bracket. In case of \
                sick leave or accident, the absent share is reduced to 30 % of the gross hourly \
                minimum wage. This aid does not change the employee's gross or net pay: it reduces \
                the real cost borne by the employer.",
            "de" => "Der Beschäftigungszuschuss ist eine staatliche Finanzhilfe, die dem Arbeitgeber \
                von der Agentur für Dienstleistungen und Zahlungen (ASP) für die Beschäftigung eines \
                schwerbehinderten Arbeitnehmers in einem angepassten Unternehmen gezahlt wird. \
                Jährlicher Pauschalbetrag je Vollzeitäquivalent, monatlich gezahlt und nach der \
                Arbeitszeit anteilig berechnet. Höhe je nach Altersgruppe. Bei Krankheit oder Unfall \
                wird der Abwesenheitsanteil auf 30 % des Brutto-Mindeststundenlohns gekürzt. Diese \
                Hilfe ändert weder Brutto- noch Nettolohn: sie senkt die tatsächlichen Arbeitgeberkosten.",
            "nl" => "De tewerkstellingssteun is een financiële steun van de Staat, betaald aan de \
                werkgever door het Agentschap voor Diensten en Betalingen (ASP), voor het in dienst \
                nemen van een werknemer met een handicap in een aangepaste onderneming. Jaarlijks \
                forfait per voltijdequivalent, maandelijks uitbetaald en geproratiseerd naar arbeidstijd. \
                Bedrag afhankelijk van de leeftijdscategorie. Bij ziekte of ongeval wordt het afwezige \
                deel verlaagd tot 30 % van het bruto minimumuurloon. Deze steun wijzigt het bruto- noch \
                het nettoloon: ze verlaagt de werkelijke kosten voor de werkgever.",
            "it" => "L'aiuto al posto di lavoro è un sostegno finanziario dello Stato, versato al \
                datore di lavoro dall'Agenzia per i servizi e i pagamenti (ASP), per l'assunzione di \
                un lavoratore disabile in un'impresa adattata. Importo forfettario annuo per equivalente \
                a tempo pieno, erogato mensilmente e proporzionato all'orario di lavoro. Importo secondo \
                la fascia di età. In caso di malattia o infortunio, la quota di assenza è ridotta al 30 % \
                del salario minimo orario lordo. Questo aiuto non modifica né il lordo né il netto del \
                dipendente: riduce il costo reale a carico del datore di lavoro.",
            "es" => "La ayuda al puesto es una ayuda financiera del Estado, abonada al empleador por \
                la Agencia de Servicios y Pagos (ASP), por emplear a un trabajador con discapacidad en \
                una empresa adaptada. Importe anual a tanto alzado por equivalente a tiempo completo, \
                pagado mensualmente y prorrateado al tiempo de trabajo. Importe según el tramo de edad. \
                En caso de baja por enfermedad o accidente, la parte ausente se reduce al 30 % del \
                salario mínimo bruto por hora. Esta ayuda no modifica ni el bruto ni el neto del \
                trabajador: reduce el coste real soportado por el empleador.",
            _ => return None,
        },
        "REDUC_SAL_HS" => match lang {
            "en" => "Reduction of employee old-age (basic and supplementary) social security \
                contributions on overtime and extra-hour pay, capped at 11.31 % (law of 24/12/2018, \
                Social Security Code art. L241-17). It is deducted from employee contributions: it \
                increases the net pay.",
            "de" => "Senkung der Arbeitnehmerbeiträge zur Rentenversicherung (Grund- und \
                Zusatzversicherung) auf die Vergütung von Über- und Mehrstunden, begrenzt auf 11,31 % \
                (Gesetz vom 24.12.2018, Sozialgesetzbuch Art. L241-17). Sie wird von den \
                Arbeitnehmerbeiträgen abgezogen und erhöht den Nettolohn.",
            "nl" => "Vermindering van de werknemersbijdragen voor het ouderdomspensioen (basis en \
                aanvullend) op de vergoeding van over- en meeruren, beperkt tot 11,31 % (wet van \
                24/12/2018, Sociale Zekerheidswet art. L241-17). Ze wordt afgetrokken van de \
                werknemersbijdragen en verhoogt het nettoloon.",
            "it" => "Riduzione dei contributi previdenziali del dipendente per la vecchiaia (di base \
                e complementare) sulla retribuzione delle ore supplementari e complementari, nel \
                limite dell'11,31 % (legge del 24/12/2018, Codice della previdenza sociale art. \
                L241-17). È dedotta dai contributi del dipendente: aumenta il netto.",
            "es" => "Reducción de las cotizaciones del trabajador a la jubilación (de base y \
                complementaria) sobre la remuneración de las horas extra y complementarias, con un \
                límite del 11,31 % (ley de 24/12/2018, Código de la Seguridad Social art. L241-17). \
                Se deduce de las cotizaciones del trabajador: aumenta el salario neto.",
            _ => return None,
        },
        "DFP_HS" => match lang {
            "en" => "Flat-rate reduction of employer contributions per overtime hour (Social \
                Security Code art. L241-18): €1.50 in companies with fewer than 20 employees, €0.50 \
                from 20 employees. It lowers the real cost borne by the employer, with no effect on \
                the employee's net pay.",
            "de" => "Pauschale Senkung der Arbeitgeberbeiträge je Überstunde (Sozialgesetzbuch \
                Art. L241-18): 1,50 € in Unternehmen mit weniger als 20 Beschäftigten, 0,50 € ab \
                20 Beschäftigten. Sie senkt die tatsächlichen Arbeitgeberkosten, ohne den Nettolohn \
                zu beeinflussen.",
            "nl" => "Forfaitaire vermindering van de werkgeversbijdragen per overuur (Sociale \
                Zekerheidswet art. L241-18): 1,50 € in ondernemingen met minder dan 20 werknemers, \
                0,50 € vanaf 20 werknemers. Ze verlaagt de werkelijke werkgeverskosten, zonder \
                invloed op het nettoloon.",
            "it" => "Riduzione forfettaria dei contributi datoriali per ogni ora supplementare \
                (Codice della previdenza sociale art. L241-18): 1,50 € nelle imprese con meno di 20 \
                dipendenti, 0,50 € a partire da 20 dipendenti. Riduce il costo reale a carico del \
                datore di lavoro, senza effetto sul netto del dipendente.",
            "es" => "Reducción a tanto alzado de las cotizaciones patronales por hora extra (Código \
                de la Seguridad Social art. L241-18): 1,50 € en empresas de menos de 20 trabajadores, \
                0,50 € a partir de 20. Reduce el coste real del empleador, sin efecto sobre el neto \
                del trabajador.",
            _ => return None,
        },
        // Dynamique — placeholders {ts_pct} {tp_pct}
        "FPT_MALADIE" => match lang {
            "en" => "Civil servants affiliated to the CNRACL fall under a special health insurance \
                scheme: the local authority pays its own rate, 11.50 % until 2017 then 9.88 % since \
                2018 (cut linked to the CSG increase), on the gross index-based salary and the NBI. \
                The civil servant pays nothing.",
            "de" => "Bei der CNRACL versicherte Beamte unterliegen einem Sondersystem der \
                Krankenversicherung: Die Gebietskörperschaft zahlt einen eigenen Satz, 11,50 % bis \
                2017, seit 2018 9,88 % (Senkung infolge der CSG-Erhöhung), auf das indexierte \
                Grundgehalt und die NBI. Der Beamte zahlt nichts.",
            "nl" => "Bij de CNRACL aangesloten ambtenaren vallen onder een bijzondere \
                ziekteverzekering: de overheid betaalt een eigen tarief, 11,50 % tot 2017 en 9,88 % \
                sinds 2018 (verlaging door de CSG-verhoging), op het geïndexeerde brutoloon en de \
                NBI. De ambtenaar betaalt niets.",
            "it" => "I funzionari iscritti alla CNRACL rientrano in un regime speciale di \
                assicurazione malattia: l'ente versa un'aliquota propria, 11,50 % fino al 2017 poi \
                9,88 % dal 2018 (riduzione legata all'aumento della CSG), sul trattamento indiciario \
                lordo e la NBI. Il funzionario non versa nulla.",
            "es" => "Los funcionarios afiliados a la CNRACL dependen de un régimen especial de \
                seguro de enfermedad: la entidad cotiza a un tipo propio, 11,50 % hasta 2017 y \
                9,88 % desde 2018 (rebaja ligada al aumento de la CSG), sobre el sueldo indiciario \
                bruto y la NBI. El funcionario no cotiza.",
            _ => return None,
        },
        "FPT_ATIACL" => match lang {
            "en" => "Tenured civil servants are not covered by the general scheme's occupational \
                accident branch: the temporary disability allowance (ATIACL), managed by the Caisse \
                des dépôts, compensates permanent disability following a service accident or an \
                occupational disease. Employer contribution of 0.40 % of the gross index-based \
                salary, excluding NBI.",
            "de" => "Verbeamtete unterliegen nicht dem Arbeitsunfallzweig des allgemeinen Systems: \
                Die von der Caisse des dépôts verwaltete vorübergehende Invaliditätszulage (ATIACL) \
                entschädigt dauerhafte Invalidität nach einem Dienstunfall oder einer \
                Berufskrankheit. Arbeitgeberbeitrag 0,40 % des indexierten Grundgehalts, ohne NBI.",
            "nl" => "Vaste ambtenaren vallen niet onder de tak arbeidsongevallen van het algemene \
                stelsel: de tijdelijke invaliditeitsuitkering (ATIACL), beheerd door de Caisse des \
                dépôts, vergoedt blijvende invaliditeit na een dienstongeval of beroepsziekte. \
                Werkgeversbijdrage van 0,40 % van het geïndexeerde brutoloon, zonder NBI.",
            "it" => "I funzionari di ruolo non rientrano nel ramo infortuni del regime generale: \
                l'indennità temporanea d'invalidità (ATIACL), gestita dalla Caisse des dépôts, \
                indennizza l'invalidità permanente dovuta a un infortunio in servizio o a una \
                malattia professionale. Contributo dell'ente dello 0,40 % del trattamento \
                indiciario lordo, NBI esclusa.",
            "es" => "Los funcionarios de carrera no dependen de la rama de accidentes de trabajo \
                del régimen general: el subsidio temporal de invalidez (ATIACL), gestionado por la \
                Caisse des dépôts, indemniza la invalidez permanente tras un accidente de servicio \
                o una enfermedad profesional. Cotización patronal del 0,40 % del sueldo indiciario \
                bruto, sin la NBI.",
            _ => return None,
        },
        "FPT_FNAL" => match lang {
            "en" => "The National Housing Aid Fund finances personal housing allowances. Authorities \
                with fewer than 50 staff: 0.10 % up to the Social Security ceiling; 50 staff or more: \
                0.50 % on the whole salary.",
            "de" => "Der Nationale Wohngeldfonds finanziert das persönliche Wohngeld. Körperschaften \
                mit weniger als 50 Bediensteten: 0,10 % bis zur Beitragsbemessungsgrenze; ab 50 \
                Bediensteten: 0,50 % auf das gesamte Gehalt.",
            "nl" => "Het Nationaal Fonds voor huursteun financiert de persoonlijke huurtoeslagen. \
                Overheden met minder dan 50 personeelsleden: 0,10 % tot het plafond van de sociale \
                zekerheid; 50 of meer: 0,50 % op het volledige loon.",
            "it" => "Il Fondo nazionale di aiuto all'alloggio finanzia gli aiuti personali \
                all'alloggio. Enti con meno di 50 dipendenti: 0,10 % entro il massimale della \
                previdenza sociale; 50 o più: 0,50 % sull'intero trattamento.",
            "es" => "El Fondo nacional de ayuda a la vivienda financia las ayudas personales a la \
                vivienda. Entidades de menos de 50 agentes: 0,10 % dentro del tope de la Seguridad \
                Social; 50 o más: 0,50 % sobre la totalidad del sueldo.",
            _ => return None,
        },
        "FPT_CSA" => match lang {
            "en" => "Employer contribution of 0.30 %, created in 2004 together with the solidarity \
                day: it funds the National Solidarity Fund for Autonomy (elderly and disabled \
                people).",
            "de" => "Arbeitgeberbeitrag von 0,30 %, 2004 zusammen mit dem Solidaritätstag \
                eingeführt: Er finanziert die Nationale Solidaritätskasse für Selbstständigkeit \
                (ältere und behinderte Menschen).",
            "nl" => "Werkgeversbijdrage van 0,30 %, in 2004 ingevoerd samen met de \
                solidariteitsdag: ze financiert het Nationaal Solidariteitsfonds voor \
                zelfredzaamheid (ouderen en personen met een handicap).",
            "it" => "Contributo dello 0,30 % a carico del datore, creato nel 2004 insieme alla \
                giornata di solidarietà: finanzia la Cassa nazionale di solidarietà per l'autonomia \
                (anziani e persone con disabilità).",
            "es" => "Contribución patronal del 0,30 %, creada en 2004 junto con la jornada de \
                solidaridad: financia la Caja nacional de solidaridad para la autonomía (personas \
                mayores y con discapacidad).",
            _ => return None,
        },
        "FPT_CNFPT" => match lang {
            "en" => "The National Centre for the Territorial Civil Service trains local government \
                staff. Compulsory employer contribution: 1 % until 2015, 0.9 % from 2016 to 2021, \
                then an apprenticeship contribution is added: 0.95 % in 2022, 1 % since 2023 (of \
                which 0.10 % for apprentice training).",
            "de" => "Das Nationale Zentrum für den kommunalen öffentlichen Dienst bildet die \
                Bediensteten der Gebietskörperschaften aus. Pflichtbeitrag des Arbeitgebers: 1 % \
                bis 2015, 0,9 % von 2016 bis 2021, dann kommt ein Ausbildungsbeitrag hinzu: 0,95 % \
                2022, 1 % seit 2023 (davon 0,10 % für die Ausbildung der Lehrlinge).",
            "nl" => "Het Nationaal Centrum voor de lokale overheidsdienst leidt het personeel van \
                de lokale overheden op. Verplichte werkgeversbijdrage: 1 % tot 2015, 0,9 % van 2016 \
                tot 2021, daarna komt er een leerlingenbijdrage bij: 0,95 % in 2022, 1 % sinds 2023 \
                (waarvan 0,10 % voor de opleiding van leerlingen).",
            "it" => "Il Centro nazionale della funzione pubblica territoriale forma il personale \
                degli enti locali. Contributo obbligatorio dell'ente: 1 % fino al 2015, 0,9 % dal \
                2016 al 2021, poi si aggiunge un contributo per l'apprendistato: 0,95 % nel 2022, \
                1 % dal 2023 (di cui 0,10 % per la formazione degli apprendisti).",
            "es" => "El Centro nacional de la función pública territorial forma al personal de las \
                entidades locales. Cotización obligatoria de la entidad: 1 % hasta 2015, 0,9 % de \
                2016 a 2021, y después se añade una cotización de aprendizaje: 0,95 % en 2022, 1 % \
                desde 2023 (de la cual 0,10 % para la formación de aprendices).",
            _ => return None,
        },
        "FPT_CNRACL" => match lang {
            "en" => "The CNRACL (Caisse Nationale de Retraite des Agents des Collectivités \
                Locales) is the mandatory pension scheme for established local civil servants. \
                It replaces both the general scheme's old-age insurance (CARSAT) and the \
                AGIRC-ARRCO supplementary pension — the civil servant therefore contributes to a \
                single fund for both basic and supplementary pension.\n\n\
                Notable differences from the private sector:\n\
                • Pension computed on the last 6 months (index-based salary), not on the best \
                25 years as in the private sector\n\
                • Target replacement rate: 75 % after 41 years and 3 quarters (2016)\n\
                • No funding: pay-as-you-go scheme\n\n\
                Phase-in 2011-2020 (Decree 2010-1749, last amended by Decree 2014-1531):\n\
                2015: 9.54 % — 2016: 9.94 % — 2017: 10.29 % — 2018: 10.56 % — 2019: 10.83 % — 2020+: 11.10 %\n\
                Employer (local authority) rate: 30.65 % from 2017 to 2023, 31.65 % in 2024 (Decree 2024-49), then raised by 3 points a year \
                (Decree 2025-86): 34.65 % in 2025, 37.65 % in 2026, 40.65 % in 2027, 43.65 % in 2028 (vs ≈ 16 % total in the private \
                sector)\n\n\
                Applied rates: employee {ts_pct} % — employer {tp_pct} %.",
            "de" => "Die CNRACL (Caisse Nationale de Retraite des Agents des Collectivités \
                Locales) ist das Pflichtrentensystem der verbeamteten Bediensteten der \
                Gebietskörperschaften. Sie ersetzt sowohl die Altersversicherung des \
                Allgemeinsystems (CARSAT) als auch die Zusatzrente AGIRC-ARRCO — der Beamte zahlt \
                also für Grund- und Zusatzrente in eine einzige Kasse ein.\n\n\
                Wesentliche Unterschiede zum Privatsektor:\n\
                • Rente auf Basis der letzten 6 Monate (Besoldung), nicht der besten 25 Jahre wie \
                im Privatsektor\n\
                • Ziel-Ersatzquote: 75 % nach 41 Jahren und 3 Quartalen (2016)\n\
                • Keine Kapitaldeckung: Umlagesystem\n\n\
                Stufenweiser Anstieg 2011-2020 (Dekret Nr. 2010-1749, zuletzt geändert durch Dekret Nr. 2014-1531):\n\
                2015: 9,54 % — 2016: 9,94 % — 2017: 10,29 % — 2018: 10,56 % — 2019: 10,83 % — 2020+: 11,10 %\n\
                Satz der Körperschaft: 30,65 % von 2017 bis 2023, 31,65 % 2024 (Dekret 2024-49), dann jährlich um 3 Punkte angehoben (Dekret 2025-86): 34,65 % 2025, 37,65 % 2026, 40,65 % 2027, 43,65 % 2028 (vs. ≈ 16 % gesamt im Privatsektor)\n\n\
                Angewandte Sätze: Bediensteter {ts_pct} % — Körperschaft {tp_pct} %.",
            "nl" => "De CNRACL (Caisse Nationale de Retraite des Agents des Collectivités \
                Locales) is het verplichte pensioenstelsel van de vastbenoemde ambtenaren van de \
                lokale besturen. Het vervangt zowel de ouderdomsverzekering van het algemene \
                stelsel (CARSAT) als het aanvullend pensioen AGIRC-ARRCO — de ambtenaar draagt dus \
                bij aan één enkele kas voor basis- en aanvullend pensioen.\n\n\
                Belangrijke verschillen met de privésector:\n\
                • Pensioen berekend op de laatste 6 maanden (weddeschaal), niet op de beste \
                25 jaar zoals in de privé\n\
                • Beoogde vervangingsratio: 75 % na 41 jaar en 3 kwartalen (2016)\n\
                • Geen kapitalisatie: repartitiestelsel\n\n\
                Geleidelijke stijging 2011-2020 (decreet nr. 2010-1749, laatst gewijzigd bij decreet nr. 2014-1531):\n\
                2015: 9,54 % — 2016: 9,94 % — 2017: 10,29 % — 2018: 10,56 % — 2019: 10,83 % — 2020+: 11,10 %\n\
                Tarief bestuur: 30,65 % van 2017 tot 2023, 31,65 % in 2024 (decreet 2024-49), daarna jaarlijks met 3 punten verhoogd (decreet 2025-86): 34,65 % in 2025, 37,65 % in 2026, 40,65 % in 2027, 43,65 % in 2028 (vs ≈ 16 % totaal in de privé)\n\n\
                Toegepaste tarieven: ambtenaar {ts_pct} % — bestuur {tp_pct} %.",
            "it" => "La CNRACL (Caisse Nationale de Retraite des Agents des Collectivités \
                Locales) è il regime pensionistico obbligatorio dei funzionari territoriali di \
                ruolo. Sostituisce sia l'assicurazione vecchiaia del regime generale (CARSAT) sia \
                la pensione complementare AGIRC-ARRCO — il funzionario versa quindi a un'unica \
                cassa per la pensione di base e complementare.\n\n\
                Differenze notevoli rispetto al settore privato:\n\
                • Pensione calcolata sugli ultimi 6 mesi (trattamento indiciario), non sui \
                25 anni migliori come nel privato\n\
                • Tasso di sostituzione obiettivo: 75 % dopo 41 anni e 3 trimestri (2016)\n\
                • Nessuna capitalizzazione: sistema a ripartizione\n\n\
                Aumento graduale 2011-2020 (decreto n. 2010-1749, modificato da ultimo dal decreto n. 2014-1531):\n\
                2015: 9,54 % — 2016: 9,94 % — 2017: 10,29 % — 2018: 10,56 % — 2019: 10,83 % — 2020+: 11,10 %\n\
                Aliquota ente: 30,65 % dal 2017 al 2023, 31,65 % nel 2024 (decreto 2024-49), poi aumentata di 3 punti l'anno (decreto 2025-86): 34,65 % nel 2025, 37,65 % nel 2026, 40,65 % nel 2027, 43,65 % nel 2028 (vs ≈ 16 % totale nel privato)\n\n\
                Aliquote applicate: agente {ts_pct} % — ente {tp_pct} %.",
            "es" => "La CNRACL (Caisse Nationale de Retraite des Agents des Collectivités \
                Locales) es el régimen obligatorio de jubilación de los funcionarios territoriales \
                titulares. Sustituye a la vez al seguro de vejez del régimen general (CARSAT) y a \
                la pensión complementaria AGIRC-ARRCO — el funcionario cotiza por tanto a una sola \
                caja para su pensión básica y complementaria.\n\n\
                Diferencias notables con el sector privado:\n\
                • Pensión calculada sobre los últimos 6 meses (salario indiciario), no sobre los \
                25 mejores años como en el privado\n\
                • Tasa de sustitución objetivo: 75 % tras 41 años y 3 trimestres (2016)\n\
                • Sin capitalización: sistema de reparto\n\n\
                Subida progresiva 2011-2020 (decreto n.º 2010-1749, modificado por última vez por el decreto n.º 2014-1531):\n\
                2015: 9,54 % — 2016: 9,94 % — 2017: 10,29 % — 2018: 10,56 % — 2019: 10,83 % — 2020+: 11,10 %\n\
                Tipo de la entidad: 30,65 % de 2017 a 2023, 31,65 % en 2024 (decreto 2024-49), luego elevado 3 puntos al año (decreto 2025-86): 34,65 % en 2025, 37,65 % en 2026, 40,65 % en 2027, 43,65 % en 2028 (vs ≈ 16 % total en el privado)\n\n\
                Tipos aplicados: agente {ts_pct} % — entidad {tp_pct} %.",
            _ => return None,
        },
        // Phrase générique « lacune assumée » (la 1re ligne, par pays, vit dans
        // i18n::non_couvert).
        "PAYS_NON_COUVERT" => match lang {
            "en" => "No figures are applied in the absence of an official source for this date \
                (acknowledged gap, nothing invented).",
            "de" => "Mangels amtlicher Quelle für dieses Datum werden keine Zahlen angewendet \
                (eingestandene Lücke, nichts erfunden).",
            "nl" => "Bij gebrek aan een officiële bron voor deze datum worden geen cijfers \
                toegepast (erkende leemte, niets verzonnen).",
            "it" => "In assenza di una fonte ufficiale per questa data non viene applicata alcuna \
                cifra (lacuna dichiarata, nulla di inventato).",
            "es" => "A falta de fuente oficial para esta fecha no se aplica ninguna cifra \
                (laguna asumida, nada inventado).",
            _ => return None,
        },
        _ => return None,
    })
}
