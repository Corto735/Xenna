// ── Dictionnaires de traduction statiques ─────────────────────────────────────
//
// Utilisés EN PRIORITÉ avant l'API MyMemory (limite 1 000 mots/jour).
// Clés = texte français brut (trimé). Valeurs = [en, de, nl, it, es] —
// le format tableau force structurellement la présence des 5 langues
// (même motif que CAT_DICT / COUNTRY_DICT).
//
// DE = Allemand standard (Hochdeutsch) — couvre Allemagne, Autriche, Suisse-D.
// NL = Néerlandais belge (Vlaams) — terminologie RH belge.
//      Différences clés vs. NL-NL : Bedrijfsvoorheffing (≠ loonheffing),
//      Loonbrief (≠ loonstrook), Bediende/Kader (≠ werknemer/kaderlid).

export const STATIC_DICT = {

  // ── Navigation / vues ────────────────────────────────────────────────────
  'VUE :':                  ['VIEW :', 'ANSICHT :', 'WEERGAVE :', 'VISTA :', 'VISTA :'],
  '⊞ BUREAU':               ['⊞ DESKTOP', '⊞ BÜRO', '⊞ BUREAU', '⊞ DESKTOP', '⊞ ESCRITORIO'],
  '☰ MOBILE':               ['☰ MOBILE', '☰ MOBIL', '☰ MOBIEL', '☰ MOBILE', '☰ MÓVIL'],
  '▦ SIMULATION ANNUELLE':  ['▦ ANNUAL SIMULATION', '▦ JAHRESSIMULATION', '▦ JAARSIMULATIE', '▦ SIMULAZIONE ANNUALE', '▦ SIMULACIÓN ANUAL'],
  'HISTOIRE':               ['HISTORY', 'GESCHICHTE', 'GESCHIEDENIS', 'STORIA', 'HISTORIA'],
  'La Forge':               ['The Forge', 'Die Schmiede', 'De Smidse', 'La Fucina', 'La Fragua'],
  'À propos':               ['About', 'Über uns', 'Over ons', 'Informazioni', 'Acerca de'],
  'Menu':                   ['Menu', 'Menü', 'Menu', 'Menu', 'Menú'],
  'Prototypes':             ['Prototypes', 'Prototypen', 'Prototypes', 'Prototipi', 'Prototipos'],
  'MENU DES PROTOTYPES':    ['PROTOTYPES MENU', 'PROTOTYPEN-MENÜ', 'MENU VAN DE PROTOTYPES', 'MENU DEI PROTOTIPI', 'MENÚ DE PROTOTIPOS'],
  'Retour':                 ['Back', 'Zurück', 'Terug', 'Indietro', 'Volver'],

  // ── Formulaire salarié ───────────────────────────────────────────────────
  'SAISIE SALARIÉ':         ['EMPLOYEE DETAILS', 'MITARBEITERDATEN', 'WERKNEMERSINVOER', 'DATI DIPENDENTE', 'DATOS DEL EMPLEADO'],
  'SAISIE':                 ['INPUT', 'EINGABE', 'INVOER', 'INSERIMENTO', 'ENTRADA'],
  'PRÉNOM':                 ['FIRST NAME', 'VORNAME', 'VOORNAAM', 'NOME', 'NOMBRE'],
  'NOM':                    ['LAST NAME', 'NACHNAME', 'ACHTERNAAM', 'COGNOME', 'APELLIDO'],
  'SALAIRE BRUT (€)':       ['GROSS SALARY (€)', 'BRUTTOGEHALT (€)', 'BRUTOLOON (€)', 'RETRIBUZIONE LORDA (€)', 'SALARIO BRUTO (€)'],
  'BRUT (€)':               ['GROSS (€)', 'BRUTTO (€)', 'BRUTO (€)', 'LORDO (€)', 'BRUTO (€)'],
  'SALAIRE BRUT (CAD)':     ['GROSS SALARY (CAD)', 'BRUTTOGEHALT (CAD)', 'BRUTOLOON (CAD)', 'RETRIBUZIONE LORDA (CAD)', 'SALARIO BRUTO (CAD)'],
  'BRUT (CAD)':             ['GROSS (CAD)', 'BRUTTO (CAD)', 'BRUTO (CAD)', 'LORDO (CAD)', 'BRUTO (CAD)'],
  'SALAIRE BRUT (USD)':     ['GROSS SALARY (USD)', 'BRUTTOGEHALT (USD)', 'BRUTOLOON (USD)', 'RETRIBUZIONE LORDA (USD)', 'SALARIO BRUTO (USD)'],
  'BRUT (USD)':             ['GROSS (USD)', 'BRUTTO (USD)', 'BRUTO (USD)', 'LORDO (USD)', 'BRUTO (USD)'],
  'SALAIRE BRUT (CHF)':     ['GROSS SALARY (CHF)', 'BRUTTOGEHALT (CHF)', 'BRUTOLOON (CHF)', 'RETRIBUZIONE LORDA (CHF)', 'SALARIO BRUTO (CHF)'],
  'BRUT (CHF)':             ['GROSS (CHF)', 'BRUTTO (CHF)', 'BRUTO (CHF)', 'LORDO (CHF)', 'BRUTO (CHF)'],

  // Paye inversée (switch Brut/Net + libellés du champ en mode net)
  'Brut':                   ['Gross', 'Brutto', 'Bruto', 'Lordo', 'Bruto'],
  'Net':                    ['Net', 'Netto', 'Netto', 'Netto', 'Neto'],
  'SALAIRE NET (€)':        ['NET SALARY (€)', 'NETTOGEHALT (€)', 'NETTOLOON (€)', 'RETRIBUZIONE NETTA (€)', 'SALARIO NETO (€)'],
  'NET (€)':                ['NET (€)', 'NETTO (€)', 'NETTO (€)', 'NETTO (€)', 'NETO (€)'],
  'SALAIRE NET (CAD)':      ['NET SALARY (CAD)', 'NETTOGEHALT (CAD)', 'NETTOLOON (CAD)', 'RETRIBUZIONE NETTA (CAD)', 'SALARIO NETO (CAD)'],
  'NET (CAD)':              ['NET (CAD)', 'NETTO (CAD)', 'NETTO (CAD)', 'NETTO (CAD)', 'NETO (CAD)'],
  'SALAIRE NET (CHF)':      ['NET SALARY (CHF)', 'NETTOGEHALT (CHF)', 'NETTOLOON (CHF)', 'RETRIBUZIONE NETTA (CHF)', 'SALARIO NETO (CHF)'],
  'NET (CHF)':              ['NET (CHF)', 'NETTO (CHF)', 'NETTO (CHF)', 'NETTO (CHF)', 'NETO (CHF)'],
  'Brut reconstitué :':     ['Reconstructed gross:', 'Rekonstruiertes Brutto:', 'Gereconstrueerd bruto:', 'Lordo ricostruito:', 'Bruto reconstruido:'],

  // Absence maladie / IJSS (subrogation + garantie du net)
  'IJSS brutes (subrogation)': ['Gross IJSS daily benefits (subrogation)', 'IJSS-Tagegelder brutto (Subrogation)', 'Bruto IJSS-uitkeringen (subrogatie)', 'IJSS lorde (surrogazione)', 'IJSS brutas (subrogación)'],
  'Ajustement du net (garantie du net)': ['Net adjustment (net guarantee)', 'Netto-Ausgleich (Nettogarantie)', 'Netto-aanpassing (nettogarantie)', 'Aggiustamento del netto (garanzia del netto)', 'Ajuste del neto (garantía del neto)'],

  // Congés payés (retenue + indemnité MAX maintien/dixième, art. L3141-24)
  'Congé payé':                ['Paid leave', 'Bezahlter Urlaub', 'Betaald verlof', 'Ferie retribuite', 'Vacaciones pagadas'],
  'Retenue congés payés':      ['Paid-leave deduction', 'Urlaubsabzug', 'Inhouding betaald verlof', 'Trattenuta ferie', 'Retención por vacaciones'],
  'Indemnité de congés payés': ['Paid-leave allowance', 'Urlaubsentgelt', 'Vakantiegeld', 'Indennità di ferie', 'Indemnización por vacaciones'],
  'Indemnité congés payés':    ['Paid-leave allowance', 'Urlaubsentgelt', 'Vakantiegeld', 'Indennità di ferie', 'Indemnización por vacaciones'],
  'règle du 1/10e':            ['1/10th rule', '1/10-Regel', '1/10e-regel', 'regola del decimo', 'regla del décimo'],
  'maintien de salaire':       ['salary maintenance', 'Lohnfortzahlung', 'loondoorbetaling', 'mantenimento salariale', 'mantenimiento salarial'],
  'Jours de congé comptés':    ['Leave days counted', 'Gezählte Urlaubstage', 'Getelde verlofdagen', 'Giorni di ferie conteggiati', 'Días de vacaciones contados'],
  'Maintien de salaire (L3141-24 II)': ['Salary maintenance (L3141-24 II)', 'Lohnfortzahlung (L3141-24 II)', 'Loondoorbetaling (L3141-24 II)', 'Mantenimento salariale (L3141-24 II)', 'Mantenimiento salarial (L3141-24 II)'],
  'Indemnité CP estimée :':    ['Estimated leave allowance:', 'Geschätztes Urlaubsentgelt:', 'Geschat vakantiegeld:', 'Indennità di ferie stimata:', 'Indemnización por vacaciones estimada:'],

  // Congé sans solde + accident du travail / maladie professionnelle
  'Congé sans solde':          ['Unpaid leave', 'Unbezahlter Urlaub', 'Onbetaald verlof', 'Congedo non retribuito', 'Permiso sin sueldo'],
  'Accident du travail / MP':  ['Work accident / occupational disease', 'Arbeitsunfall / Berufskrankheit', 'Arbeidsongeval / beroepsziekte', 'Infortunio sul lavoro / malattia professionale', 'Accidente laboral / enfermedad profesional'],
  'Aucune indemnité — retenue sèche (ni maintien, ni IJSS)': ['No allowance — plain deduction (no maintenance, no IJSS)', 'Keine Leistung — reiner Abzug (weder Fortzahlung noch IJSS)', 'Geen uitkering — droge inhouding (geen doorbetaling, geen IJSS)', 'Nessuna indennità — sola trattenuta (né mantenimento né IJSS)', 'Sin indemnización — retención seca (ni mantenimiento ni IJSS)'],
  'IJSS AT/MP (60 %/80 % sans carence) et maintien calculés avec le bulletin': ['Work-accident IJSS (60 %/80 %, no waiting period) and maintenance computed with the payslip', 'AT/MP-IJSS (60 %/80 %, ohne Karenz) und Fortzahlung mit der Abrechnung berechnet', 'AT/MP-IJSS (60 %/80 %, zonder wachttijd) en doorbetaling berekend met de loonbrief', 'IJSS infortunio (60 %/80 %, senza carenza) e mantenimento calcolati con la busta paga', 'IJSS accidente (60 %/80 %, sin carencia) y mantenimiento calculados con la nómina'],
  'SJR (brut ÷ 30,42, plafonné)': ['Reference daily wage (gross ÷ 30.42, capped)', 'Referenz-Tageslohn (Brutto ÷ 30,42, gedeckelt)', 'Referentiedagloon (bruto ÷ 30,42, geplafonneerd)', 'Salario giornaliero di riferimento (lordo ÷ 30,42, con tetto)', 'Salario diario de referencia (bruto ÷ 30,42, con tope)'],

  // Frises visuelles du maintien / IJSS (en-tête, titres, légendes, indicateurs)
  'Indemnités journalières (IJSS)': ['Daily benefits (IJSS)', 'Krankengeld (IJSS)', 'Dagvergoedingen (IJSS)', 'Indennità giornaliere (IJSS)', 'Prestaciones diarias (IJSS)'],
  'Début de l\'arrêt':          ['Start of sick leave', 'Beginn der Krankschreibung', 'Begin van het ziekteverlof', 'Inizio dell\'assenza', 'Inicio de la baja'],
  'Carence de maintien':        ['Employer waiting period', 'Karenzzeit der Lohnfortzahlung', 'Wachttijd loondoorbetaling', 'Periodo di carenza del mantenimento', 'Periodo de carencia del mantenimiento'],
  'Maintien à':                 ['Maintenance at', 'Fortzahlung zu', 'Doorbetaling tegen', 'Mantenimento al', 'Mantenimiento al'],
  'Non indemnisé (week-end/férié ou hors barème)': ['Not compensated (weekend/holiday or beyond scale)', 'Nicht vergütet (Wochenende/Feiertag oder außerhalb des Satzes)', 'Niet vergoed (weekend/feestdag of buiten schaal)', 'Non indennizzato (weekend/festivo o fuori tabella)', 'No indemnizado (fin de semana/festivo o fuera de baremo)'],
  'Non indemnisé':              ['Not compensated', 'Nicht vergütet', 'Niet vergoed', 'Non indennizzato', 'No indemnizado'],
  'Carence IJSS (3 jours)':     ['IJSS waiting period (3 days)', 'IJSS-Karenzzeit (3 Tage)', 'IJSS-wachttijd (3 dagen)', 'Carenza IJSS (3 giorni)', 'Carencia IJSS (3 días)'],
  'IJSS à':                     ['IJSS at', 'IJSS zu', 'IJSS tegen', 'IJSS al', 'IJSS al'],
  'Hors subrogation — IJSS versées directement par la CPAM': ['Outside subrogation — benefits paid directly to the employee by the health fund', 'Außerhalb der Forderungsübernahme — Krankengeld wird direkt von der Krankenkasse gezahlt', 'Buiten subrogatie — uitkeringen rechtstreeks door de ziektekostenkas betaald', 'Fuori surrogazione — indennità versate direttamente dalla cassa malattia', 'Fuera de subrogación — prestaciones abonadas directamente por la caja de enfermedad'],
  'du SJB':                     ['of the daily base wage', 'des Tagesgrundlohns', 'van het dagloon', 'del salario giornaliero base', 'del salario diario base'],
  'du SJR':                     ['of the reference daily wage', 'des Referenz-Tageslohns', 'van het referentiedagloon', 'del salario giornaliero di riferimento', 'del salario diario de referencia'],
  'Perte de salaire (net avant impôt)': ['Salary loss (net before tax)', 'Lohnverlust (Netto vor Steuer)', 'Loonverlies (netto vóór belasting)', 'Perdita salariale (netto ante imposte)', 'Pérdida salarial (neto antes de impuestos)'],
  'Coût réel employeur de l\'absence': ['Real employer cost of absence', 'Tatsächliche Arbeitgeberkosten der Abwesenheit', 'Werkelijke werkgeverskosten van het verzuim', 'Costo reale datore di lavoro dell\'assenza', 'Coste real del empleador por la ausencia'],
  'Arrêt à cheval sur plusieurs mois': ['Sick leave spanning several months', 'Krankschreibung über mehrere Monate', 'Ziekteverlof over meerdere maanden', 'Assenza a cavallo di più mesi', 'Baja a caballo entre varios meses'],
  'Jours retenus sur ce bulletin': ['Days retained on this payslip', 'Auf dieser Abrechnung berücksichtigte Tage', 'Op deze loonbrief opgenomen dagen', 'Giorni conteggiati su questa busta', 'Días considerados en esta nómina'],
  'Le reste de l\'arrêt figure sur les autres bulletins de paie.': ['The rest of the leave appears on the other payslips.', 'Der Rest der Krankschreibung erscheint auf den anderen Abrechnungen.', 'De rest van het verlof staat op de andere loonbrieven.', 'Il resto dell\'assenza figura sulle altre buste paga.', 'El resto de la baja figura en las otras nóminas.'],

  // Panneaux f(x) des lignes d'absence
  'Salaire mensuel':          ['Monthly salary', 'Monatsgehalt', 'Maandloon', 'Retribuzione mensile', 'Salario mensual'],
  'Jours d\'absence comptés': ['Absence days counted', 'Gezählte Abwesenheitstage', 'Getelde afwezigheidsdagen', 'Giorni di assenza conteggiati', 'Días de ausencia contados'],
  'Diviseur mensuel':         ['Monthly divisor', 'Monatsdivisor', 'Maanddeler', 'Divisore mensile', 'Divisor mensual'],
  'Retenue absence':          ['Absence deduction', 'Abwesenheitsabzug', 'Inhouding afwezigheid', 'Trattenuta assenza', 'Retención por ausencia'],
  'Maintien de salaire':      ['Salary maintenance', 'Lohnfortzahlung', 'Loondoorbetaling', 'Mantenimento salariale', 'Mantenimiento salarial'],
  'IJSS brutes':              ['Gross IJSS benefits', 'IJSS-Tagegelder brutto', 'Bruto IJSS-uitkeringen', 'IJSS lorde', 'IJSS brutas'],
  'IJSS brutes reversées':    ['Gross IJSS passed on', 'Weitergeleitete IJSS brutto', 'Doorgestorte bruto IJSS', 'IJSS lorde riversate', 'IJSS brutas transferidas'],
  'SJB (× 3 ÷ 91,25)':        ['Daily base wage (× 3 ÷ 91.25)', 'Tagesgrundlohn (× 3 ÷ 91,25)', 'Dagloon (× 3 ÷ 91,25)', 'Salario giornaliero base (× 3 ÷ 91,25)', 'Salario diario base (× 3 ÷ 91,25)'],
  'IJ journalière (50 %)':    ['Daily benefit (50 %)', 'Tagegeld (50 %)', 'Daguitkering (50 %)', 'Indennità giornaliera (50 %)', 'Prestación diaria (50 %)'],
  'Assiette de référence (salaire − retenue + maintien)': ['Reference base (salary − deduction + maintenance)', 'Referenzgrundlage (Gehalt − Abzug + Fortzahlung)', 'Referentiegrondslag (loon − inhouding + doorbetaling)', 'Base di riferimento (salario − trattenuta + mantenimento)', 'Base de referencia (salario − retención + mantenimiento)'],
  'Net de référence = net(assiette de référence)': ['Reference net = net(reference base)', 'Referenznetto = Netto(Referenzgrundlage)', 'Referentienetto = netto(referentiegrondslag)', 'Netto di riferimento = netto(base di riferimento)', 'Neto de referencia = neto(base de referencia)'],
  'Cible hors IJSS (net de référence − IJSS)': ['Target excluding IJSS (reference net − IJSS)', 'Ziel ohne IJSS (Referenznetto − IJSS)', 'Doel zonder IJSS (referentienetto − IJSS)', 'Obiettivo senza IJSS (netto di riferimento − IJSS)', 'Objetivo sin IJSS (neto de referencia − IJSS)'],
  'Assiette résolue par dichotomie': ['Base solved by bisection', 'Durch Bisektion gelöste Grundlage', 'Grondslag opgelost via bisectie', 'Base risolta per dicotomia', 'Base resuelta por dicotomía'],
  'Ajustement (réf. − IJSS − assiette)': ['Adjustment (ref. − IJSS − base)', 'Ausgleich (Ref. − IJSS − Grundlage)', 'Aanpassing (ref. − IJSS − grondslag)', 'Aggiustamento (rif. − IJSS − base)', 'Ajuste (ref. − IJSS − base)'],
  'Net après cotisations (assiette − cotisations salariales)': ['Net after contributions (base − employee contributions)', 'Netto nach Beiträgen (Grundlage − Arbeitnehmerbeiträge)', 'Netto na bijdragen (grondslag − werknemersbijdragen)', 'Netto dopo i contributi (base − contributi dipendente)', 'Neto tras cotizaciones (base − cotizaciones del trabajador)'],
  'Net à payer':              ['Net pay', 'Nettolohn', 'Nettoloon', 'Netto in busta', 'Neto a pagar'],
  'STATUT':                 ['STATUS', 'STATUS', 'STATUUT', 'INQUADRAMENTO', 'CATEGORÍA'],
  'Non-cadre':              ['Non-executive', 'Nicht-leitend', 'Bediende', 'Impiegato', 'No ejecutivo'],
  'Cadre':                  ['Executive', 'Leitend', 'Kader', 'Quadro', 'Ejecutivo'],
  'DATE DE SIMULATION':     ['SIMULATION DATE', 'ABRECHNUNGSDATUM', 'BEREKENINGSDATUM', 'DATA DI SIMULAZIONE', 'FECHA DE SIMULACIÓN'],
  'ANNÉE':                  ['YEAR', 'JAHR', 'JAAR', 'ANNO', 'AÑO'],
  'PAYS/RÉGION':            ['COUNTRY/REGION', 'LAND/REGION', 'LAND/REGIO', 'PAESE/REGIONE', 'PAÍS/REGIÓN'],
  'PARAMÈTRES':             ['PARAMETERS', 'PARAMETER', 'PARAMETERS', 'PARAMETRI', 'PARÁMETROS'],
  'Convention':             ['Agreement', 'Tarifvertrag', 'Cao', 'Contratto', 'Convenio'],
  'Ancienneté':             ['Seniority', 'Betriebszugehörigkeit', 'Anciënniteit', 'Anzianità', 'Antigüedad'],
  'Heures / semaine':       ['Hours / week', 'Stunden / Woche', 'Uren / week', 'Ore / settimana', 'Horas / semana'],
  'Heures / mois':          ['Hours / month', 'Stunden / Monat', 'Uren / maand', 'Ore / mese', 'Horas / mes'],

  // ── Paramètres avancés ───────────────────────────────────────────────────
  'Assujetti à l\'impôt à la source (IS)': ['Subject to withholding tax (IS)', 'Quellensteuer pflichtig (IS)', 'Onderworpen aan bedrijfsvoorheffing (IS)', 'Soggetto a imposta alla fonte (IS)', 'Sujeto a retención en origen (IS)'],
  'Canton':                 ['Canton', 'Kanton', 'Kanton', 'Cantone', 'Cantón'],
  '— Sélectionner —':       ['— Select —', '— Auswählen —', '— Selecteren —', '— Selezionare —', '— Seleccionar —'],
  'Tarif IS':               ['Withholding tax rate', 'Quellensteuer-Tarif', 'Tarief bedrijfsvoorheffing', 'Tariffa imposta alla fonte', 'Tarifa de retención'],

  // ── Boutons ──────────────────────────────────────────────────────────────
  '[ CALCULER ]':           ['[ CALCULATE ]', '[ BERECHNEN ]', '[ BEREKENEN ]', '[ CALCOLA ]', '[ CALCULAR ]'],
  '[ SIMULER L\'ANNÉE ]':   ['[ SIMULATE THE YEAR ]', '[ JAHR SIMULIEREN ]', '[ JAAR SIMULEREN ]', '[ SIMULA L\'ANNO ]', '[ SIMULAR EL AÑO ]'],

  // ── Messages vides / chargement ──────────────────────────────────────────
  'Saisissez un salaire et cliquez sur [ CALCULER ] pour générer le bulletin': [
    'Enter a salary and click [ CALCULATE ] to generate the payslip',
    'Geben Sie ein Gehalt ein und klicken Sie auf [ BERECHNEN ], um die Gehaltsabrechnung zu erstellen',
    'Voer een loon in en klik op [ BEREKENEN ] om de loonbrief te genereren',
    'Inserisci una retribuzione e clicca su [ CALCOLA ] per generare la busta paga',
    'Introduzca un salario y haga clic en [ CALCULAR ] para generar la nómina',
  ],
  '▶ Cliquez sur une ligne de cotisation pour afficher son explication historique et la référence légale': [
    '▶ Click on a contribution line to display its historical explanation and legal reference',
    '▶ Klicken Sie auf eine Beitragszeile, um die historische Erklärung und den Rechtsgrundlage anzuzeigen',
    '▶ Klik op een bijdragelijn om de historische uitleg en de wettelijke referentie te tonen',
    '▶ Clicca su una riga di contributo per visualizzare la spiegazione storica e il riferimento normativo',
    '▶ Haga clic en una línea de cotización para ver su explicación histórica y la referencia legal',
  ],
  'En attente de saisie…':  ['Waiting for input…', 'Auf Eingabe warten…', 'Wachten op invoer…', 'In attesa di inserimento…', 'Esperando entrada…'],
  'En attente de saisie...': ['Waiting for input…', 'Auf Eingabe warten…', 'Wachten op invoer…', 'In attesa di inserimento…', 'Esperando entrada…'],
  'Saisissez un salaire brut mensuel et une année, puis cliquez sur [ SIMULER L\'ANNÉE ].': [
    'Enter a monthly gross salary and a year, then click [ SIMULATE THE YEAR ].',
    'Geben Sie einen monatlichen Bruttolohn und ein Jahr ein, dann klicken Sie auf [ JAHR SIMULIEREN ].',
    'Voer een maandelijks brutoloon en een jaar in, en klik dan op [ JAAR SIMULEREN ].',
    'Inserisci una retribuzione lorda mensile e un anno, poi clicca su [ SIMULA L\'ANNO ].',
    'Introduzca un salario bruto mensual y un año, luego haga clic en [ SIMULAR EL AÑO ].',
  ],
  'Calcul en cours…':       ['Calculating…', 'Berechnung läuft…', 'Berekening bezig…', 'Calcolo in corso…', 'Calculando…'],

  // ── Barre récap desktop ──────────────────────────────────────────────────
  '▸ SALAIRE BRUT':         ['▸ GROSS SALARY', '▸ BRUTTOGEHALT', '▸ BRUTOLOON', '▸ RETRIBUZIONE LORDA', '▸ SALARIO BRUTO'],
  '▸ RETENUES':             ['▸ DEDUCTIONS', '▸ ABZÜGE', '▸ INHOUDINGEN', '▸ TRATTENUTE', '▸ RETENCIONES'],
  '▸ NET À PAYER':          ['▸ NET PAY', '▸ NETTOLOHN', '▸ NETTOLOON', '▸ NETTO IN BUSTA', '▸ NETO A PAGAR'],
  '▸ CHARGES PAT.':         ['▸ EMPLOYER CONTRIB.', '▸ ARBEITGEB.-BEITR.', '▸ WERKGEVERSBIJDR.', '▸ ONERI DATORE', '▸ CARGAS PATRONALES'],
  '▸ SUPER BRUT':           ['▸ TOTAL COST', '▸ GESAMTKOSTEN', '▸ TOTALE LOONKOST', '▸ COSTO TOTALE', '▸ COSTE TOTAL'],
  '▸ COÛT TOTAL EMPLOYEUR': ['▸ TOTAL EMPLOYER COST', '▸ ARBEITGEBER-GESAMTKOSTEN', '▸ TOTALE LOONKOST', '▸ COSTO TOTALE DATORE', '▸ COSTE TOTAL EMPRESA'],
  'Montant net social':     ['Net social amount', 'Sozialer Nettobetrag', 'Sociaal nettobedrag', 'Importo netto sociale', 'Importe neto social'],
  'Cot. salariales':        ['Employee contributions', 'Arbeitnehmerabgaben', 'Werknemersbijdragen', 'Contributi dipendente', 'Cotizaciones del trabajador'],
  'Impôt à la source':      ['Withholding tax', 'Quellensteuer', 'Bedrijfsvoorheffing', 'Imposta alla fonte', 'Retención en origen'],
  'IRPEF':                  ['IRPEF', 'IRPEF', 'IRPEF', 'IRPEF', 'IRPEF'],
  'Bonus cuneo fiscale':    ['Tax wedge bonus', 'Steuerkeilbonus', 'Lastenverlagingsbonus', 'Bonus cuneo fiscale', 'Bono cuña fiscal'],
  'PAS':                    ['Withholding tax (PAS)', 'Quellensteuer', 'Bedrijfsvoorheffing', 'Ritenuta alla fonte (PAS)', 'Retención en origen (PAS)'],
  'Total retenues':         ['Total deductions', 'Gesamtabzüge', 'Totale inhoudingen', 'Totale trattenute', 'Total retenciones'],

  // ── Table des cotisations ────────────────────────────────────────────────
  'COTISATION':             ['CONTRIBUTION', 'BEITRAG', 'BIJDRAGE', 'CONTRIBUTO', 'COTIZACIÓN'],
  'BASE':                   ['BASE', 'BEMESSUNGSGRUNDLAGE', 'BEREKENINGSBASIS', 'BASE', 'BASE'],
  'TAUX SAL.':              ['EMPLOYEE RATE', 'ARBEITN.-SATZ', 'WERK.-TARIEF', 'ALIQUOTA DIP.', 'TIPO TRAB.'],
  'PART SALARIÉ':           ['EMPLOYEE SHARE', 'ARBEITNEHMERANTEIL', 'WERKNEMERSAANDEEL', 'QUOTA DIPENDENTE', 'PARTE TRABAJADOR'],
  'TAUX PAT.':              ['EMPLOYER RATE', 'ARBEITGEB.-SATZ', 'WERKGEV.-TARIEF', 'ALIQUOTA DAT.', 'TIPO EMPR.'],
  'PART PATRONALE':         ['EMPLOYER SHARE', 'ARBEITGEBERANTEIL', 'WERKGEVERSAANDEEL', 'QUOTA DATORE', 'PARTE EMPRESA'],
  'TOTAUX':                 ['TOTALS', 'SUMMEN', 'TOTALEN', 'TOTALI', 'TOTALES'],
  'TOTAL ALLÈGEMENTS PATRONAUX': ['TOTAL EMPLOYER RELIEF', 'GESAMTE ARBEITGEBERENTLASTUNGEN', 'TOTALE WERKGEVERSVERMINDERINGEN', 'TOTALE SGRAVI DATORIALI', 'TOTAL REDUCCIONES PATRONALES'],
  '── COTISATIONS ──':      ['── CONTRIBUTIONS ──', '── BEITRÄGE ──', '── BIJDRAGEN ──', '── CONTRIBUTI ──', '── COTIZACIONES ──'],
  '── ALLÈGEMENTS PATRONAUX ──': ['── EMPLOYER RELIEF ──', '── ARBEITGEBERENTLASTUNGEN ──', '── WERKGEVERSVERMINDERINGEN ──', '── SGRAVI DATORIALI ──', '── REDUCCIONES PATRONALES ──'],

  // ── Vue mobile ───────────────────────────────────────────────────────────
  'BULLETIN DE PAYE':       ['PAYSLIP', 'GEHALTSABRECHNUNG', 'LOONBRIEF', 'BUSTA PAGA', 'NÓMINA'],
  'Salaire de base brut':   ['Gross base salary', 'Bruttogehalt', 'Brutoloon', 'Retribuzione base lorda', 'Salario base bruto'],
  'TOTAL cotisations sociales': ['TOTAL social contributions', 'GESAMTE Sozialbeiträge', 'TOTALE sociale bijdragen', 'TOTALE contributi sociali', 'TOTAL cotizaciones sociales'],
  'TOTAL cotisations salariales': ['TOTAL employee contributions', 'GESAMTE Arbeitnehmerbeiträge', 'TOTALE werknemersbijdragen', 'TOTALE contributi dipendente', 'TOTAL cotizaciones del trabajador'],
  'TOTAL charges patronales':   ['TOTAL employer contributions', 'GESAMTE Arbeitgeberbeiträge', 'TOTALE werkgeversbijdragen', 'TOTALE oneri datoriali', 'TOTAL cargas patronales'],
  'NET IMPOSABLE':          ['TAXABLE NET', 'STEUERPFLICHTIGES NETTOEINKOMMEN', 'BELASTBAAR NETTOLOON', 'NETTO IMPONIBILE', 'NETO IMPONIBLE'],
  'Prélèvement à la source': ['Withholding tax (PAS)', 'Quellensteuer (PAS)', 'Bedrijfsvoorheffing', 'Ritenuta alla fonte (PAS)', 'Retención en origen (PAS)'],
  'NET À PAYER':            ['NET PAY', 'NETTOLOHN', 'NETTOLOON', 'NETTO IN BUSTA', 'NETO A PAGAR'],
  'TOTAL allègements':      ['TOTAL relief', 'GESAMTE Entlastungen', 'TOTALE verminderingen', 'TOTALE sgravi', 'TOTAL reducciones'],
  'SUPER BRUT (coût employeur)': ['TOTAL COST (employer)', 'GESAMTARBEITSKOSTEN (Arbeitgeber)', 'TOTALE LOONKOST (werkgever)', 'COSTO TOTALE (datore)', 'COSTE TOTAL (empresa)'],
  'COÛT TOTAL EMPLOYEUR':   ['TOTAL EMPLOYER COST', 'ARBEITGEBER-GESAMTKOSTEN', 'TOTALE LOONKOST', 'COSTO TOTALE DATORE', 'COSTE TOTAL EMPRESA'],
  'MONTANT NET SOCIAL':     ['NET SOCIAL AMOUNT', 'SOZIALER NETTOBETRAG', 'SOCIAAL NETTOBEDRAG', 'IMPORTO NETTO SOCIALE', 'IMPORTE NETO SOCIAL'],
  'simulation au':          ['simulation as of', 'Simulation zum', 'simulatie op', 'simulazione al', 'simulación a'],

  // ── Comprendre son bulletin (oct. 2026) : cascade, droits, comparateurs ──
  'Salaire brut':            ['Gross salary', 'Bruttogehalt', 'Brutoloon', 'Retribuzione lorda', 'Salario bruto'],
  'Cotisations salariales':  ['Employee contributions', 'Arbeitnehmerbeiträge', 'Werknemersbijdragen', 'Contributi a carico del dipendente', 'Cotizaciones del trabajador'],
  'CSG et CRDS':             ['CSG and CRDS (social levies)', 'CSG und CRDS (Sozialabgaben)', 'CSG en CRDS (sociale heffingen)', 'CSG e CRDS (prelievi sociali)', 'CSG y CRDS (contribuciones sociales)'],
  'Net à payer avant impôt': ['Net pay before tax', 'Nettolohn vor Steuern', 'Nettoloon vóór belasting', 'Netto prima delle imposte', 'Neto antes de impuestos'],
  'Net payé':                ['Net paid', 'Ausgezahlter Nettolohn', 'Uitbetaald nettoloon', 'Netto pagato', 'Neto pagado'],
  'Avantages en nature':     ['Benefits in kind', 'Sachbezüge', 'Voordelen van alle aard', 'Fringe benefit', 'Retribuciones en especie'],
  'IJSS nettes (subrogation)': ['Net sick pay benefits (subrogation)', 'Nettokrankengeld (Forderungsübergang)', 'Netto ziekte-uitkeringen (subrogatie)', 'Indennità di malattia nette (surrogazione)', 'Prestaciones netas por enfermedad (subrogación)'],
  'Frais professionnels':    ['Business expenses', 'Berufliche Aufwendungen', 'Beroepskosten', 'Spese professionali', 'Gastos profesionales'],
  "à déclarer pour la prime d'activité et le RSA": ['to be declared for in-work benefit (prime d’activité) and RSA', 'für Aktivitätsprämie und RSA anzugeben', 'aan te geven voor de activiteitspremie en het RSA', 'da dichiarare per il premio di attività e l’RSA', 'a declarar para la prima de actividad y el RSA'],

  'CE QUE CE MOIS VOUS OUVRE COMME DROITS': ['WHAT THIS MONTH EARNS YOU IN ENTITLEMENTS', 'WELCHE ANSPRÜCHE DIESER MONAT BEGRÜNDET', 'WELKE RECHTEN DEZE MAAND U OPLEVERT', 'I DIRITTI CHE QUESTO MESE VI APRE', 'LOS DERECHOS QUE ESTE MES LE GENERA'],
  'POINTS DE VIGILANCE': ['POINTS TO WATCH', 'HINWEISE', 'AANDACHTSPUNTEN', 'PUNTI DI ATTENZIONE', 'PUNTOS DE ATENCIÓN'],

  'Écart':                   ['Difference', 'Abweichung', 'Verschil', 'Differenza', 'Diferencia'],
  'Part salarié':            ['Employee share', 'Arbeitnehmeranteil', 'Werknemersaandeel', 'Quota dipendente', 'Parte del trabajador'],
  'Part patronale':          ['Employer share', 'Arbeitgeberanteil', 'Werkgeversaandeel', 'Quota datore', 'Parte de la empresa'],
  'Charges patronales':      ['Employer contributions', 'Arbeitgeberbeiträge', 'Werkgeversbijdragen', 'Oneri a carico del datore', 'Cargas patronales'],
  'Coût total employeur':    ['Total employer cost', 'Arbeitgeber-Gesamtkosten', 'Totale loonkost', 'Costo totale per il datore', 'Coste total para la empresa'],


  'COMME SUR MON BULLETIN':  ['AS ON MY PAYSLIP', 'WIE AUF MEINER ABRECHNUNG', 'ZOALS OP MIJN LOONBRIEF', 'COME SULLA MIA BUSTA PAGA', 'COMO EN MI NÓMINA'],
  'DÉTAIL':                  ['DETAIL', 'DETAIL', 'DETAIL', 'DETTAGLIO', 'DETALLE'],
  'Santé':                   ['Health', 'Gesundheit', 'Gezondheid', 'Salute', 'Salud'],
  'Accidents du travail & mal. professionnelles': ['Work accidents & occupational diseases', 'Arbeitsunfälle & Berufskrankheiten', 'Arbeidsongevallen & beroepsziekten', 'Infortuni sul lavoro & malattie professionali', 'Accidentes de trabajo y enfermedades profesionales'],
  'Famille':                 ['Family', 'Familie', 'Gezin', 'Famiglia', 'Familia'],
  'Autres cotisations et contributions': ['Other contributions', 'Sonstige Beiträge und Abgaben', 'Andere bijdragen en heffingen', 'Altri contributi', 'Otras cotizaciones y contribuciones'],
  "CSG déduct. de l'impôt sur le revenu": ['CSG deductible from income tax', 'Von der Einkommensteuer abziehbare CSG', 'CSG aftrekbaar van de inkomstenbelasting', 'CSG deducibile dall’imposta sul reddito', 'CSG deducible del impuesto sobre la renta'],
  "CSG/CRDS non déduct. de l'impôt sur le revenu": ['CSG/CRDS not deductible from income tax', 'Nicht abziehbare CSG/CRDS', 'CSG/CRDS niet aftrekbaar van de inkomstenbelasting', 'CSG/CRDS non deducibile dall’imposta sul reddito', 'CSG/CRDS no deducible del impuesto sobre la renta'],
  "Assurance maladie, maternité, invalidité et décès : remboursement des soins, indemnités journalières en arrêt, pension d'invalidité, capital décès.": ['Health, maternity, disability and death insurance: reimbursement of care, daily sick pay, disability pension, death benefit.', 'Kranken-, Mutterschafts-, Invaliditäts- und Todesfallversicherung: Erstattung von Behandlungen, Krankengeld, Invalidenrente, Sterbegeld.', 'Verzekering ziekte, moederschap, invaliditeit en overlijden: terugbetaling van zorg, ziekte-uitkeringen, invaliditeitspensioen, overlijdenskapitaal.', 'Assicurazione malattia, maternità, invalidità e decesso: rimborso delle cure, indennità di malattia, pensione di invalidità, capitale in caso di decesso.', 'Seguro de enfermedad, maternidad, invalidez y fallecimiento: reembolso de la atención, prestaciones diarias, pensión de invalidez, capital por fallecimiento.'],
  "À la charge de l'employeur seul : couvre les accidents du travail et de trajet et les maladies professionnelles. Le taux dépend des risques de l'entreprise.": ['Paid by the employer only: covers work and commuting accidents and occupational diseases. The rate depends on the company’s risks.', 'Allein vom Arbeitgeber getragen: deckt Arbeits- und Wegeunfälle sowie Berufskrankheiten. Der Satz hängt von den Risiken des Unternehmens ab.', 'Enkel ten laste van de werkgever: dekt arbeids- en wegongevallen en beroepsziekten. Het tarief hangt af van de risico’s van de onderneming.', 'A carico del solo datore: copre infortuni sul lavoro e in itinere e malattie professionali. L’aliquota dipende dai rischi dell’impresa.', 'A cargo exclusivo de la empresa: cubre los accidentes de trabajo y de trayecto y las enfermedades profesionales. El tipo depende de los riesgos de la empresa.'],
  "Ouvre vos droits à la retraite : régime de base de la Sécurité sociale (trimestres) et retraite complémentaire (points).": ['Builds your pension rights: social security basic scheme (quarters) and supplementary pension (points).', 'Begründet Ihre Rentenansprüche: Grundsicherung der Sozialversicherung (Quartale) und Zusatzrente (Punkte).', 'Opent uw pensioenrechten: basisstelsel van de sociale zekerheid (kwartalen) en aanvullend pensioen (punten).', 'Apre i vostri diritti alla pensione: regime di base della sicurezza sociale (trimestri) e pensione complementare (punti).', 'Genera sus derechos de jubilación: régimen básico de la seguridad social (trimestres) y pensión complementaria (puntos).'],
  "Finance les prestations familiales. À la charge de l'employeur seul.": ['Funds family benefits. Paid by the employer only.', 'Finanziert die Familienleistungen. Allein vom Arbeitgeber getragen.', 'Financiert de gezinsbijslag. Enkel ten laste van de werkgever.', 'Finanzia le prestazioni familiari. A carico del solo datore.', 'Financia las prestaciones familiares. A cargo exclusivo de la empresa.'],
  "Finance l'assurance chômage et l'AGS, qui garantit le paiement des salaires si l'employeur fait faillite.": ['Funds unemployment insurance and the AGS, which guarantees wages if the employer goes bankrupt.', 'Finanziert die Arbeitslosenversicherung und die AGS, die die Löhne bei Insolvenz des Arbeitgebers garantiert.', 'Financiert de werkloosheidsverzekering en de AGS, die de lonen waarborgt bij faillissement van de werkgever.', 'Finanzia l’assicurazione contro la disoccupazione e l’AGS, che garantisce i salari in caso di fallimento del datore.', 'Financia el seguro de desempleo y la AGS, que garantiza los salarios si la empresa quiebra.'],
  "Les autres lignes du bulletin, souvent à la charge de l'employeur seul.": ['The other payslip lines, often paid by the employer only.', 'Die übrigen Zeilen der Abrechnung, oft allein vom Arbeitgeber getragen.', 'De overige lijnen van de loonbrief, vaak enkel ten laste van de werkgever.', 'Le altre righe della busta paga, spesso a carico del solo datore.', 'Las demás líneas de la nómina, a menudo a cargo exclusivo de la empresa.'],
  "Contribution sociale généralisée : finance la Sécurité sociale sans ouvrir de droits. Cette part est retirée de votre revenu imposable.": ['General social contribution: funds social security without creating entitlements. This part is removed from your taxable income.', 'Allgemeiner Sozialbeitrag: finanziert die Sozialversicherung, ohne Ansprüche zu begründen. Dieser Teil wird vom steuerpflichtigen Einkommen abgezogen.', 'Algemene sociale bijdrage: financiert de sociale zekerheid zonder rechten te openen. Dit deel wordt van uw belastbaar inkomen afgetrokken.', 'Contributo sociale generalizzato: finanzia la sicurezza sociale senza generare diritti. Questa parte è sottratta dal reddito imponibile.', 'Contribución social generalizada: financia la seguridad social sin generar derechos. Esta parte se resta de su renta imponible.'],
  "Part de CSG et CRDS (remboursement de la dette sociale) qui reste imposable : retenue sur votre salaire, elle entre pourtant dans le net imposable.": ['Part of CSG and CRDS (social debt repayment) that remains taxable: deducted from your pay, yet included in taxable net income.', 'Teil von CSG und CRDS (Tilgung der Sozialschuld), der steuerpflichtig bleibt: vom Lohn einbehalten, aber im steuerpflichtigen Netto enthalten.', 'Deel van CSG en CRDS (aflossing van de sociale schuld) dat belastbaar blijft: ingehouden op uw loon, maar toch opgenomen in het belastbaar netto.', 'Parte di CSG e CRDS (rimborso del debito sociale) che resta imponibile: trattenuta sul salario, rientra comunque nel netto imponibile.', 'Parte de CSG y CRDS (reembolso de la deuda social) que sigue tributando: retenida de su salario, se incluye sin embargo en el neto imponible.'],

  'Taux PAS':                ['PAS rate', 'PAS-Satz', 'PAS-tarief', 'Aliquota PAS', 'Tipo PAS'],
  'Domicile fiscal':         ['Tax residence', 'Steuerlicher Wohnsitz', 'Fiscale woonplaats', 'Domicilio fiscale', 'Domicilio fiscal'],
  'Contrat court (≤ 2 mois)': ['Short contract (≤ 2 months)', 'Kurzer Vertrag (≤ 2 Monate)', 'Kort contract (≤ 2 maanden)', 'Contratto breve (≤ 2 mesi)', 'Contrato corto (≤ 2 meses)'],
  'Cas types':               ['Sample cases', 'Beispielfälle', 'Voorbeeldgevallen', 'Casi tipo', 'Casos tipo'],
  'VEILLE RÉGLEMENTAIRE ET LÉGISLATIVE': ['REGULATORY AND LEGISLATIVE MONITORING', 'REGULATORISCHE UND GESETZLICHE BEOBACHTUNG', 'OPVOLGING VAN REGELGEVING EN WETGEVING', 'MONITORAGGIO NORMATIVO E LEGISLATIVO', 'VIGILANCIA REGLAMENTARIA Y LEGISLATIVA'],

  // ── Simulation annuelle ──────────────────────────────────────────────────
  'MOIS':        ['MONTH', 'MONAT', 'MAAND', 'MESE', 'MES'],
  'SMIC':        ['MINIMUM WAGE', 'MINDESTLOHN', 'MINIMUMLOON', 'SALARIO MINIMO', 'SALARIO MÍNIMO'],
  'BRUT':        ['GROSS', 'BRUTTO', 'BRUTO', 'LORDO', 'BRUTO'],
  'RETENUES SAL.':  ['EMPLOYEE DEDUCT.', 'ARBEITN.-ABZÜGE', 'WERK.-INHOUDINGEN', 'TRATTENUTE DIP.', 'RETENC. TRAB.'],
  'CHARGES PAT.':   ['EMPLOYER CONTRIB.', 'ARBEITGEB.-BEITR.', 'WERKGEV.-BIJDR.', 'ONERI DATORE', 'CARGAS PATR.'],
  'FILLON':      ['FILLON', 'FILLON', 'FILLON', 'FILLON', 'FILLON'],
  'Δ RÉGUL.':    ['Δ ADJUST.', 'Δ REGULIER.', 'Δ REGULARISATIE', 'Δ REGOLARIZZ.', 'Δ REGULARIZ.'],
  'NET':         ['NET', 'NETTO', 'NETTO', 'NETTO', 'NETO'],
  'COÛT EMPL.':  ['EMPLOYER COST', 'GESAMTKOSTEN', 'TOTALE KOST', 'COSTO DAT.', 'COSTE EMPR.'],
  'TOTAL':       ['TOTAL', 'GESAMT', 'TOTAAL', 'TOTALE', 'TOTAL'],
  'ÉCONOMIE FILLON (annuelle)': ['FILLON SAVINGS (annual)', 'FILLON-ERSPARNIS (jährlich)', 'FILLON-BESPARING (jaarlijks)', 'RISPARMIO FILLON (annuale)', 'AHORRO FILLON (anual)'],
  'TAUX FILLON MOYEN':      ['AVERAGE FILLON RATE', 'DURCHSCHNITTLICHER FILLON-SATZ', 'GEMIDDELD FILLON-TARIEF', 'ALIQUOTA FILLON MEDIA', 'TIPO FILLON MEDIO'],
  'COÛT EMPLOYEUR ANNUEL':  ['ANNUAL EMPLOYER COST', 'JÄHRLICHE ARBEITGEBERKOSTEN', 'JAARLIJKSE LOONKOST WERKGEVER', 'COSTO DATORIALE ANNUO', 'COSTE PATRONAL ANUAL'],
  'SIMULATION AU':          ['SIMULATION AS OF', 'SIMULATION ZUM', 'SIMULATIE OP', 'SIMULAZIONE AL', 'SIMULACIÓN A'],

  // ── Catégories de cotisations ────────────────────────────────────────────
  'Sécurité Sociale':        ['Social security', 'Sozialversicherung', 'Sociale zekerheid', 'Sicurezza sociale', 'Seguridad social'],
  'CSG/CRDS':                ['CSG/CRDS', 'CSG/CRDS', 'CSG/CRDS', 'CSG/CRDS', 'CSG/CRDS'],
  'Retraite complémentaire': ['Supplementary pension', 'Zusatzrente', 'Aanvullend pensioen', 'Pensione complementare', 'Pensión complementaria'],
  'Prévoyance':              ['Occupational benefits', 'Vorsorge', 'Aanvullende verzekering', 'Previdenza', 'Previsión'],
  'Chômage':                 ['Unemployment', 'Arbeitslosigkeit', 'Werkloosheid', 'Disoccupazione', 'Desempleo'],
  'Allègement':              ['Relief', 'Entlastung', 'Vermindering', 'Sgravio', 'Reducción'],
  '1er pilier':              ['First pillar', '1. Säule', '1e pijler', 'Primo pilastro', 'Primer pilar'],
  'Assurance chômage':       ['Unemployment insurance', 'Arbeitslosenversicherung', 'Werkloosheidsverzekering', 'Assicurazione disoccupazione', 'Seguro de desempleo'],
  'Assurance accidents':     ['Accident insurance', 'Unfallversicherung', 'Arbeidsongevallenverzekering', 'Assicurazione infortuni', 'Seguro de accidentes'],
  'Prévoyance maladie':      ['Health provision', 'Krankentaggeld', 'Ziektedagvergoeding', 'Previdenza malattia', 'Previsión de enfermedad'],
  'Prévoyance (LPP)':        ['Occupational pension (LPP)', 'Berufliche Vorsorge (BVG)', 'Beroepspensioen (BVV)', 'Previdenza professionale (LPP)', 'Previsión profesional (LPP)'],
  'Assurance pension':       ['Pension insurance', 'Rentenversicherung', 'Pensioensverzekering', 'Assicurazione pensione', 'Seguro de pensión'],
  'Assurance maladie':       ['Health insurance', 'Krankenversicherung', 'Ziekteverzekering', 'Assicurazione malattia', 'Seguro de enfermedad'],
  'Assurance dépendance':    ['Long-term care insurance', 'Pflegeversicherung', 'Zorgverzekering (afhankelijkheid)', 'Assicurazione dipendenza', 'Seguro de dependencia'],
  'Mutualité des employeurs':["Employers' mutual fund", 'Arbeitgebergegenseitigkeit', 'Werkgeversmutualiteit', 'Mutua datori di lavoro', 'Mutualidad de empleadores'],
  'Previdenza sociale':      ['Social security (IT)', 'Sozialversicherung (IT)', 'Sociale zekerheid (IT)', 'Previdenza sociale', 'Seguridad social (IT)'],
  'Disoccupazione':          ['Unemployment (IT)', 'Arbeitslosigkeit (IT)', 'Werkloosheid (IT)', 'Disoccupazione', 'Desempleo (IT)'],
  'Assicurazione infortuni': ['Accident insurance (IT)', 'Unfallversicherung (IT)', 'Arbeidsongevallenverzekering (IT)', 'Assicurazione infortuni', 'Seguro de accidentes (IT)'],
  'Fine rapporto':           ['End-of-service reserve (TFR)', 'Abfindungsrücklage', 'Eindejaarspremie (TFR)', 'Fine rapporto (TFR)', 'Reserva fin de servicio (TFR)'],
  'Bonus IRPEF':             ['IRPEF bonus', 'IRPEF-Bonus', 'IRPEF-bonus', 'Bonus IRPEF', 'Bono IRPEF'],
  'Imposta':                 ['Income tax', 'Steuer', 'Belasting', 'Imposta', 'Impuesto'],
  'Imposta regionale':       ['Regional tax', 'Regionale Steuer', 'Regionale belasting', 'Imposta regionale', 'Impuesto regional'],
  'Retraite fédérale':       ['Federal pension', 'Bundesrente', 'Federaal pensioen', 'Pensione federale', 'Pensión federal'],
  'Retraite Québec':         ['Quebec pension (QPP)', 'Québec-Rente (RRQ)', 'Québec-pensioen (RRQ)', 'Pensione Québec (RRQ)', 'Pensión de Quebec (RRQ)'],
  'Chômage fédéral':         ['Federal unemployment', 'Bundesarbeitslosenvers.', 'Federale werkloosheidsverzekering', 'Disoccupazione federale', 'Desempleo federal'],
  'Parentalité Québec':      ['Quebec parental insurance (QPIP)', 'Québec-Elternzeit (RQAP)', 'Québec-ouderschapsverlof (RQAP)', 'Assicurazione parentale Québec (RQAP)', 'Seguro parental de Quebec (RQAP)'],
  'Santé Québec':            ['Quebec health fund (FSS)', 'Québec-Gesundheitsfonds (FSS)', 'Québec-gezondheidsfonds (FSS)', 'Fondo sanitario Québec (FSS)', 'Fondo de salud de Quebec (FSS)'],
  'Impôt fédéral':           ['Federal tax', 'Bundessteuer', 'Federale belasting', 'Imposta federale', 'Impuesto federal'],
  'Impôt provincial':        ['Provincial tax', 'Provinzsteuer', 'Gewestelijke belasting', 'Imposta provinciale', 'Impuesto provincial'],
  'Autres':                  ['Other', 'Sonstige', 'Overige', 'Altro', 'Otros'],

  // ── Formules / labels techniques ─────────────────────────────────────────
  'Taux salarial':           ['Employee rate', 'Arbeitnehmersatz', 'Werknemerstarief', 'Aliquota dipendente', 'Tipo del trabajador'],
  'Taux patronal':           ['Employer rate', 'Arbeitgebersatz', 'Werkgeverstarief', 'Aliquota datoriale', 'Tipo patronal'],
  'Montant salarial':        ['Employee amount', 'Arbeitnehmerbetrag', 'Werknemersbedrag', 'Importo dipendente', 'Importe del trabajador'],
  'Montant patronal':        ['Employer amount', 'Arbeitgeberbetrag', 'Werkgeversbedrag', 'Importo datoriale', 'Importe patronal'],
  'Montant allègement':      ['Relief amount', 'Entlastungsbetrag', 'Verminderingsbedrag', 'Importo sgravio', 'Importe de la reducción'],
  'Net imposable':           ['Taxable net', 'Steuerpflichtiges Netto', 'Belastbaar nettoloon', 'Netto imponibile', 'Neto imponible'],
  'taux effectif':           ['effective rate', 'effektiver Satz', 'effectief tarief', 'aliquota effettiva', 'tipo efectivo'],
  'Tranche mensuelle':       ['Monthly bracket', 'Monatliche Steuerklasse', 'Maandelijkse belastingschijf', 'Scaglione mensile', 'Tramo mensual'],
  'Base imposée':            ['Taxed base', 'Steuerpflichtige Basis', 'Belastbare basis', 'Base imponibile', 'Base gravada'],
  'Taux':                    ['Rate', 'Satz', 'Tarief', 'Aliquota', 'Tipo'],
  'Retenue':                 ['Deduction', 'Einbehalt', 'Inhouding', 'Trattenuta', 'Retención'],

  // ── App meta ─────────────────────────────────────────────────────────────
  '// simulateur pédagogique de bulletin de paye français et international · v0.1.9': [
    '// educational simulator for French and international payslips · v0.1.9',
    '// pädagogischer Simulator für französische und internationale Gehaltsabrechnungen · v0.1.9',
    '// educatieve simulator voor Franse en internationale loonbrieven · v0.1.9',
    '// simulatore didattico di buste paga francesi e internazionali · v0.1.9',
    '// simulador pedagógico de nóminas francesas e internacionales · v0.1.9',
  ],
  'paye ton bulletin':       ['your payslip', 'Deine Gehaltsabrechnung', 'Jouw loonbrief', 'la tua busta paga', 'tu nómina'],

  // ── Accessibilité ────────────────────────────────────────────────────────
  'ACCESSIBILITÉ':           ['ACCESSIBILITY', 'BARRIEREFREIHEIT', 'TOEGANKELIJKHEID', 'ACCESSIBILITÀ', 'ACCESIBILIDAD'],
  'Mode malvoyant':          ['Low-vision mode', 'Sehbehindertenmodus', 'Modus slechtzienden', 'Modalità ipovedenti', 'Modo baja visión'],
  'Zoom ×2':                 ['Zoom ×2', 'Zoom ×2', 'Zoom ×2', 'Zoom ×2', 'Zoom ×2'],
  'Mode noir & blanc':       ['Black & white mode', 'Schwarz-Weiß-Modus', 'Zwart-witmodus', 'Modalità bianco e nero', 'Modo blanco y negro'],
  'Mode dactylo':            ['Typewriter mode', 'Schreibmaschinenmodus', 'Typemachinemodus', 'Modalità macchina da scrivere', 'Modo máquina de escribir'],
  'Mode Minitel':            ['Minitel mode', 'Minitel-Modus', 'Minitel-modus', 'Modalità Minitel', 'Modo Minitel'],
  'POLICE D\'ÉCRITURE':      ['FONT', 'SCHRIFTART', 'LETTERTYPE', 'CARATTERE', 'TIPOGRAFÍA'],

  // ── Erreurs ──────────────────────────────────────────────────────────────
  'Salaire brut invalide — saisir un montant positif.': [
    'Invalid gross salary — enter a positive amount.',
    'Ungültiger Bruttolohn — Bitte einen positiven Betrag eingeben.',
    'Ongeldig brutoloon — voer een positief bedrag in.',
    'Retribuzione lorda non valida — inserire un importo positivo.',
    'Salario bruto no válido — introduzca un importe positivo.',
  ],
  '⚠ Salaire brut invalide — saisir un montant positif.': [
    '⚠ Invalid gross salary — enter a positive amount.',
    '⚠ Ungültiger Bruttolohn — Bitte einen positiven Betrag eingeben.',
    '⚠ Ongeldig brutoloon — voer een positief bedrag in.',
    '⚠ Retribuzione lorda non valida — inserire un importo positivo.',
    '⚠ Salario bruto no válido — introduzca un importe positivo.',
  ],
  'Salaire net invalide — saisir un montant positif.': [
    'Invalid net salary — enter a positive amount.',
    'Ungültiger Nettolohn — Bitte einen positiven Betrag eingeben.',
    'Ongeldig nettoloon — voer een positief bedrag in.',
    'Retribuzione netta non valida — inserire un importo positivo.',
    'Salario neto no válido — introduzca un importe positivo.',
  ],
  '⚠ Année invalide.':       ['⚠ Invalid year.', '⚠ Ungültiges Jahr.', '⚠ Ongeldig jaar.', '⚠ Anno non valido.', '⚠ Año no válido.'],
  'ERREUR :':                ['ERROR :', 'FEHLER :', 'FOUT :', 'ERRORE :', 'ERROR :'],
  'Traduction échouée :':    ['Translation failed :', 'Übersetzung fehlgeschlagen :', 'Vertaling mislukt :', 'Traduzione non riuscita :', 'Traducción fallida :'],

  // ── Quizz community ──────────────────────────────────────────────────────
  'Aucune entrée pour ce pays.':        ['No entries for this country.', 'Keine Einträge für dieses Land.', 'Geen gegevens voor dit land.', 'Nessuna voce per questo paese.', 'Sin entradas para este país.'],
  'chargement…':                        ['loading…', 'wird geladen…', 'laden…', 'caricamento…', 'cargando…'],
  'Pseudo requis.':                     ['Nickname required.', 'Nickname erforderlich.', 'Gebruikersnaam vereist.', 'Nickname richiesto.', 'Se requiere un alias.'],
  'Minimum 5 questions requises.':      ['At least 5 questions required.', 'Mindestens 5 Fragen erforderlich.', 'Minimaal 5 vragen vereist.', 'Minimo 5 domande richieste.', 'Se requieren al menos 5 preguntas.'],
  '✓ Score soumis !':                   ['✓ Score submitted!', '✓ Punktzahl eingereicht!', '✓ Score ingediend!', '✓ Punteggio inviato!', '✓ ¡Puntuación enviada!'],
  'SOUMETTRE':                          ['SUBMIT', 'EINREICHEN', 'INDIENEN', 'INVIA', 'ENVIAR'],
  '💡 Proposer une question':           ['💡 Suggest a question', '💡 Frage vorschlagen', '💡 Vraag voorstellen', '💡 Proponi una domanda', '💡 Proponer una pregunta'],
  '// Proposer une question':           ['// Suggest a question', '// Frage vorschlagen', '// Vraag voorstellen', '// Proponi una domanda', '// Proponer una pregunta'],
  'QUESTION *':                         ['QUESTION *', 'FRAGE *', 'VRAAG *', 'DOMANDA *', 'PREGUNTA *'],
  'RÉPONSE':                            ['ANSWER', 'ANTWORT', 'ANTWOORD', 'RISPOSTA', 'RESPUESTA'],
  'SOURCE LÉGALE':                      ['LEGAL SOURCE', 'RECHTSGRUNDLAGE', 'WETTELIJKE BRON', 'FONTE NORMATIVA', 'FUENTE LEGAL'],
  'PSEUDO':                             ['NICKNAME', 'NICKNAME', 'GEBRUIKERSNAAM', 'NICKNAME', 'ALIAS'],
  'ENVOYER':                            ['SEND', 'SENDEN', 'VERZENDEN', 'INVIA', 'ENVIAR'],
  '✓ Merci pour votre contribution !':  ['✓ Thank you for your contribution!', '✓ Danke für Ihren Beitrag!', '✓ Bedankt voor uw bijdrage!', '✓ Grazie per il tuo contributo!', '✓ ¡Gracias por su contribución!'],
  'Question requise.':                  ['Question required.', 'Frage erforderlich.', 'Vraag vereist.', 'Domanda richiesta.', 'Se requiere una pregunta.'],
  'BONNE RÉPONSE':                      ['CORRECT ANSWER', 'RICHTIGE ANTWORT', 'JUIST ANTWOORD', 'RISPOSTA CORRETTA', 'RESPUESTA CORRECTA'],
  'RÉPONSES ALTERNATIVES':              ['ALTERNATIVE ANSWERS', 'ALTERNATIVE ANTWORTEN', 'ALTERNATIEVE ANTWOORDEN', 'RISPOSTE ALTERNATIVE', 'RESPUESTAS ALTERNATIVAS'],
  'MAUVAISES RÉPONSES / DISTRACTEURS':  ['WRONG ANSWERS / DISTRACTORS', 'FALSCHE ANTWORTEN / DISTRAKTOREN', 'FOUT ANTWOORDEN / DISTRACTOREN', 'RISPOSTE ERRATE / DISTRATTORI', 'RESPUESTAS INCORRECTAS / DISTRACTORES'],
  '🗳 Voter pour une question':          ['🗳 Vote for a question', '🗳 Für eine Frage abstimmen', '🗳 Stemmen op een vraag', '🗳 Vota una domanda', '🗳 Votar por una pregunta'],
  '// Questions proposées par la communauté': ['// Community-suggested questions', '// Von der Community vorgeschlagene Fragen', '// Door de community voorgestelde vragen', '// Domande proposte dalla community', '// Preguntas propuestas por la comunidad'],
  'Aucune suggestion pour ce pays.':    ['No suggestions for this country.', 'Keine Vorschläge für dieses Land.', 'Geen suggesties voor dit land.', 'Nessun suggerimento per questo paese.', 'Sin sugerencias para este país.'],
  '✓ voté':                             ['✓ voted', '✓ abgestimmt', '✓ gestemd', '✓ votato', '✓ votado'],
  '👍 voter':                           ['👍 vote', '👍 abstimmen', '👍 stemmen', '👍 vota', '👍 votar'],
};

// ── Index de langue pour les tables [en, de, nl, it, es] ──────────────────────
const _LANG_IDX = { en: 0, de: 1, nl: 2, it: 3, es: 4 };

/// Traduit un texte statique de l'UI ; renvoie undefined si absent du
/// dictionnaire (le repli MyMemory/français est géré par l'appelant).
export function trStatic(raw, lang) {
  const idx = _LANG_IDX[lang];
  if (idx === undefined) return undefined;      // fr ou langue inconnue
  const row = STATIC_DICT[raw];
  return row ? row[idx] : undefined;
}

// ── Catégories de cotisation (champ `categorie`) ─────────────────────────────
// Clé = valeur brute émise par le backend (français canonique + variantes
// historiques en langue locale). Valeurs = [en, de, nl, it, es].
// La valeur brute reste la clé logique côté front (filtres/CAT_CLASS) ; seul
// l'AFFICHAGE est traduit via trCat().
export const CAT_DICT = {
  'Ajout manuel':            ['Manual addition', 'Manuell hinzugefügt', 'Handmatig toegevoegd', 'Aggiunta manuale', 'Añadido manual'],
  'Sécurité sociale':        ['Social security', 'Sozialversicherung', 'Sociale zekerheid', 'Sicurezza sociale', 'Seguridad social'],
  'Sécurité Sociale':        ['Social security', 'Sozialversicherung', 'Sociale zekerheid', 'Sicurezza sociale', 'Seguridad social'],
  'Previdenza sociale':      ['Social security', 'Sozialversicherung', 'Sociale zekerheid', 'Previdenza sociale', 'Seguridad social'],
  'Assurance maladie':       ['Health insurance', 'Krankenversicherung', 'Ziektekostenverzekering', 'Assicurazione malattia', 'Seguro de enfermedad'],
  'Assurance pension':       ['Pension insurance', 'Rentenversicherung', 'Pensioenverzekering', 'Assicurazione pensione', 'Seguro de pensión'],
  'Assurance chômage':       ['Unemployment insurance', 'Arbeitslosenversicherung', 'Werkloosheidsverzekering', 'Assicurazione disoccupazione', 'Seguro de desempleo'],
  'Chômage':                 ['Unemployment', 'Arbeitslosigkeit', 'Werkloosheid', 'Disoccupazione', 'Desempleo'],
  'Disoccupazione':          ['Unemployment', 'Arbeitslosigkeit', 'Werkloosheid', 'Disoccupazione', 'Desempleo'],
  'Assurance dépendance':    ['Long-term care insurance', 'Pflegeversicherung', 'Zorgverzekering (langdurig)', 'Assicurazione dipendenza', 'Seguro de dependencia'],
  'Assurance accidents':     ['Accident insurance', 'Unfallversicherung', 'Ongevallenverzekering', 'Assicurazione infortuni', 'Seguro de accidentes'],
  'Assicurazione infortuni': ['Accident insurance', 'Unfallversicherung', 'Ongevallenverzekering', 'Assicurazione infortuni', 'Seguro de accidentes'],
  'Accidents du travail':    ['Work accidents', 'Arbeitsunfälle', 'Arbeidsongevallen', 'Infortuni sul lavoro', 'Accidentes laborales'],
  'Retraite':                ['Pension', 'Rente', 'Pensioen', 'Pensione', 'Jubilación'],
  'Retraite complémentaire': ['Supplementary pension', 'Zusatzrente', 'Aanvullend pensioen', 'Pensione complementare', 'Pensión complementaria'],
  'Retraite (CNRACL)':       ['Pension (CNRACL)', 'Rente (CNRACL)', 'Pensioen (CNRACL)', 'Pensione (CNRACL)', 'Jubilación (CNRACL)'],
  'Prévoyance':              ['Occupational benefits', 'Vorsorge', 'Voorzorg', 'Previdenza', 'Previsión'],
  'Prévoyance (LPP)':        ['Occupational pension (LPP)', 'Berufliche Vorsorge (BVG)', 'Beroepsvoorzorg (LPP)', 'Previdenza professionale (LPP)', 'Previsión profesional (LPP)'],
  'Prévoyance maladie':      ['Health provision', 'Krankenvorsorge', 'Ziektevoorzorg', 'Previdenza malattia', 'Previsión de enfermedad'],
  '1er pilier':              ['First pillar', 'Erste Säule', 'Eerste pijler', 'Primo pilastro', 'Primer pilar'],
  'CSG/CRDS':                ['CSG/CRDS', 'CSG/CRDS', 'CSG/CRDS', 'CSG/CRDS', 'CSG/CRDS'],
  'Impôt sur le revenu':     ['Income tax', 'Einkommensteuer', 'Inkomstenbelasting', 'Imposta sul reddito', 'Impuesto sobre la renta'],
  'Imposta':                 ['Income tax', 'Einkommensteuer', 'Inkomstenbelasting', 'Imposta sul reddito', 'Impuesto sobre la renta'],
  'Imposta regionale':       ['Regional tax', 'Regionalsteuer', 'Regionale belasting', 'Imposta regionale', 'Impuesto regional'],
  'Impôt à la source':       ['Withholding tax', 'Quellensteuer', 'Bronbelasting', 'Imposta alla fonte', 'Retención en origen'],
  'Impôt fédéral':           ['Federal tax', 'Bundessteuer', 'Federale belasting', 'Imposta federale', 'Impuesto federal'],
  "Impôt d'État":            ['State tax', 'Bundesstaatssteuer', 'Deelstaatbelasting', 'Imposta statale', 'Impuesto estatal'],
  'Impôt provincial':        ['Provincial tax', 'Provinzsteuer', 'Provinciale belasting', 'Imposta provinciale', 'Impuesto provincial'],
  'Retraite fédérale':       ['Federal pension', 'Bundesrente', 'Federaal pensioen', 'Pensione federale', 'Pensión federal'],
  'Chômage fédéral':         ['Federal unemployment', 'Bundesarbeitslosigkeit', 'Federale werkloosheid', 'Disoccupazione federale', 'Desempleo federal'],
  'Retraite Québec':         ['Quebec pension', 'Rente Québec', 'Pensioen Québec', 'Pensione Québec', 'Pensión de Quebec'],
  'Taxe locale':             ['Local tax', 'Kommunalsteuer', 'Lokale belasting', 'Imposta locale', 'Impuesto local'],
  'Formation professionnelle':['Vocational training', 'Berufsbildung', 'Beroepsopleiding', 'Formazione professionale', 'Formación profesional'],
  'Garantie salariale':      ['Wage guarantee', 'Lohngarantie', 'Loongarantie', 'Garanzia salariale', 'Garantía salarial'],
  'Garantie emploi':         ['Employment guarantee', 'Beschäftigungsgarantie', 'Werkgelegenheidsgarantie', 'Garanzia occupazione', 'Garantía de empleo'],
  "Aide à l'emploi":         ['Employment support', 'Beschäftigungshilfe', 'Werkgelegenheidssteun', "Sostegno all'occupazione", 'Ayuda al empleo'],
  'Allègement':              ['Relief', 'Entlastung', 'Verlichting', 'Sgravio', 'Reducción'],
  'Allegement':              ['Relief', 'Entlastung', 'Verlichting', 'Sgravio', 'Reducción'],
  'Réduction patronale':     ['Employer relief', 'Arbeitgeberentlastung', 'Werkgeversvermindering', 'Sgravio datore di lavoro', 'Reducción patronal'],
  'Réduction salariale':     ['Employee relief', 'Arbeitnehmerentlastung', 'Werknemersvermindering', 'Sgravio dipendente', 'Reducción salarial'],
  'Mutualité des employeurs':["Employers' mutual fund", 'Arbeitgeber-Ausgleichskasse', 'Werkgeversfonds', 'Mutua datori di lavoro', 'Mutualidad de empleadores'],
  'Cotisations patronales':  ['Employer contributions', 'Arbeitgeberbeiträge', 'Werkgeversbijdragen', 'Contributi datoriali', 'Cotizaciones patronales'],
  'Fine rapporto':           ['End-of-service reserve', 'Abfindungsrücklage', 'Eindedienstreserve', 'Fine rapporto', 'Reserva fin de servicio'],
  'Réserve retraite':        ['Pension reserve', 'Rentenrücklage', 'Pensioenreserve', 'Riserva pensione', 'Reserva de pensión'],
  'Bonus IRPEF':             ['IRPEF bonus', 'IRPEF-Bonus', 'IRPEF-bonus', 'Bonus IRPEF', 'Bono IRPEF'],
  'Parentalité Québec':      ['Quebec parental insurance', 'Elternversicherung Québec', 'Ouderschapsverzekering Québec', 'Assicurazione parentale Québec', 'Seguro parental de Quebec'],
  'Santé Québec':            ['Quebec health', 'Gesundheit Québec', 'Gezondheid Québec', 'Sanità Québec', 'Salud Quebec'],
  'Heures supplémentaires':  ['Overtime', 'Überstunden', 'Overuren', 'Straordinari', 'Horas extra'],
  'Autres':                  ['Other', 'Sonstige', 'Overige', 'Altro', 'Otros'],
  'Information':             ['Information', 'Information', 'Informatie', 'Informazione', 'Información'],
};

/// Traduit l'AFFICHAGE d'une catégorie ; renvoie la valeur brute en repli (fr).
export function trCat(raw, lang) {
  const idx = _LANG_IDX[lang];
  if (idx === undefined) return raw;            // fr ou langue inconnue
  const row = CAT_DICT[raw];
  return row ? row[idx] : raw;
}

// ── Noms de pays et sous-régions (sélecteur + libellés) ──────────────────────
// Clé = nom français. Valeurs = [en, de, nl, it, es]. Pré-injectées dans le
// cache de traduction (translateApp) pour éviter MyMemory sur ces libellés.
export const COUNTRY_DICT = {
  'France': ['France', 'Frankreich', 'Frankrijk', 'Francia', 'Francia'],
  'Fonction publique': ['Civil service', 'Öffentlicher Dienst', 'Overheid', 'Pubblico impiego', 'Función pública'],
  'Entreprise adaptée (AAP)': ['Adapted enterprise (AAP)', 'Inklusionsbetrieb (AAP)', 'Aangepast bedrijf (AAP)', 'Impresa adattata (AAP)', 'Empresa adaptada (AAP)'],
  'Convention collective': ['Collective agreement', 'Tarifvertrag', 'Cao', 'Contratto collettivo', 'Convenio colectivo'],
  'CONVENTION COLLECTIVE APPLIQUÉE :': ['APPLICABLE COLLECTIVE AGREEMENT:', 'ANGEWANDTER TARIFVERTRAG:', 'TOEGEPASTE CAO:', 'CONTRATTO COLLETTIVO APPLICATO:', 'CONVENIO COLECTIVO APLICADO:'],
  'Convention collective nationale des transports routiers et activités auxiliaires du transport': ['French national collective agreement for road transport and ancillary transport activities', 'Französischer Branchentarifvertrag für Straßentransport und Hilfstätigkeiten des Verkehrs', 'Franse nationale cao voor het wegvervoer en de hulpactiviteiten van het vervoer', 'Contratto collettivo nazionale francese dei trasporti su strada e delle attività ausiliarie dei trasporti', 'Convenio colectivo nacional francés de transporte por carretera y actividades auxiliares del transporte'],
  'Salarié':                ['Employee', 'Arbeitnehmer', 'Werknemer', 'Dipendente', 'Empleado'],
  'Entreprise':             ['Company', 'Unternehmen', 'Onderneming', 'Azienda', 'Empresa'],
  'Statut':                 ['Status', 'Status', 'Statuut', 'Qualifica', 'Categoría'],
  '∅ Régime général':      ['∅ General rules', '∅ Allgemeine Regelung', '∅ Algemene regeling', '∅ Regime generale', '∅ Régimen general'],
  'Alsace-Moselle': ['Alsace-Moselle', 'Elsass-Mosel', 'Alsace-Moselle', 'Alsazia-Mosella', 'Alsacia-Mosela'],
  'Allemagne': ['Germany', 'Deutschland', 'Duitsland', 'Germania', 'Alemania'],
  'Andorre': ['Andorra', 'Andorra', 'Andorra', 'Andorra', 'Andorra'],
  'Angleterre': ['England', 'England', 'Engeland', 'Inghilterra', 'Inglaterra'],
  'Autriche': ['Austria', 'Österreich', 'Oostenrijk', 'Austria', 'Austria'],
  'Belgique': ['Belgium', 'Belgien', 'België', 'Belgio', 'Bélgica'],
  'Flandres': ['Flanders', 'Flandern', 'Vlaanderen', 'Fiandre', 'Flandes'],
  'Wallonie': ['Wallonia', 'Wallonien', 'Wallonië', 'Vallonia', 'Valonia'],
  'Bruxelles': ['Brussels', 'Brüssel', 'Brussel', 'Bruxelles', 'Bruselas'],
  'Bulgarie': ['Bulgaria', 'Bulgarien', 'Bulgarije', 'Bulgaria', 'Bulgaria'],
  'Chypre': ['Cyprus', 'Zypern', 'Cyprus', 'Cipro', 'Chipre'],
  'Croatie': ['Croatia', 'Kroatien', 'Kroatië', 'Croazia', 'Croacia'],
  'Danemark': ['Denmark', 'Dänemark', 'Denemarken', 'Danimarca', 'Dinamarca'],
  'Espagne': ['Spain', 'Spanien', 'Spanje', 'Spagna', 'España'],
  'Estonie': ['Estonia', 'Estland', 'Estland', 'Estonia', 'Estonia'],
  'Finlande': ['Finland', 'Finnland', 'Finland', 'Finlandia', 'Finlandia'],
  'Grèce': ['Greece', 'Griechenland', 'Griekenland', 'Grecia', 'Grecia'],
  'Hongrie': ['Hungary', 'Ungarn', 'Hongarije', 'Ungheria', 'Hungría'],
  'Irlande': ['Ireland', 'Irland', 'Ierland', 'Irlanda', 'Irlanda'],
  'Italie': ['Italy', 'Italien', 'Italië', 'Italia', 'Italia'],
  'Lettonie': ['Latvia', 'Lettland', 'Letland', 'Lettonia', 'Letonia'],
  'Lituanie': ['Lithuania', 'Litauen', 'Litouwen', 'Lituania', 'Lituania'],
  'Luxembourg': ['Luxembourg', 'Luxemburg', 'Luxemburg', 'Lussemburgo', 'Luxemburgo'],
  'Malte': ['Malta', 'Malta', 'Malta', 'Malta', 'Malta'],
  'Monaco': ['Monaco', 'Monaco', 'Monaco', 'Monaco', 'Mónaco'],
  'Pays-Bas': ['Netherlands', 'Niederlande', 'Nederland', 'Paesi Bassi', 'Países Bajos'],
  'Pologne': ['Poland', 'Polen', 'Polen', 'Polonia', 'Polonia'],
  'Portugal': ['Portugal', 'Portugal', 'Portugal', 'Portogallo', 'Portugal'],
  'Roumanie': ['Romania', 'Rumänien', 'Roemenië', 'Romania', 'Rumanía'],
  'Slovaquie': ['Slovakia', 'Slowakei', 'Slowakije', 'Slovacchia', 'Eslovaquia'],
  'Slovénie': ['Slovenia', 'Slowenien', 'Slovenië', 'Slovenia', 'Eslovenia'],
  'Suède': ['Sweden', 'Schweden', 'Zweden', 'Svezia', 'Suecia'],
  'Suisse': ['Switzerland', 'Schweiz', 'Zwitserland', 'Svizzera', 'Suiza'],
  'Tchéquie': ['Czechia', 'Tschechien', 'Tsjechië', 'Cechia', 'Chequia'],
  'Canada': ['Canada', 'Kanada', 'Canada', 'Canada', 'Canadá'],
  'États-Unis': ['United States', 'Vereinigte Staaten', 'Verenigde Staten', 'Stati Uniti', 'Estados Unidos'],
  'Mexique': ['Mexico', 'Mexiko', 'Mexico', 'Messico', 'México'],
  'Brésil': ['Brazil', 'Brasilien', 'Brazilië', 'Brasile', 'Brasil'],
  'Émirats arabes unis': ['United Arab Emirates', 'Vereinigte Arabische Emirate', 'Verenigde Arabische Emiraten', 'Emirati Arabi Uniti', 'Emiratos Árabes Unidos'],
  'Inde': ['India', 'Indien', 'India', 'India', 'India'],
  'Québec': ['Quebec', 'Québec', 'Quebec', 'Québec', 'Quebec'],
  'Japon': ['Japan', 'Japan', 'Japan', 'Giappone', 'Japón'],
  'Chine': ['China', 'China', 'China', 'Cina', 'China'],
  'Corée du Sud': ['South Korea', 'Südkorea', 'Zuid-Korea', 'Corea del Sud', 'Corea del Sur'],
  'Australie': ['Australia', 'Australien', 'Australië', 'Australia', 'Australia'],
  'Nouvelle-Zélande': ['New Zealand', 'Neuseeland', 'Nieuw-Zeeland', 'Nuova Zelanda', 'Nueva Zelanda'],
};
