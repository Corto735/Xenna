// ── Gabarits de phrases à valeurs, en six langues ───────────────────────────
// Les dictionnaires de lang.js traduisent des nœuds de texte FIXES. Une phrase
// qui porte des chiffres (« le net payé passe de 2 394,02 € à… ») ne peut pas
// y figurer : sans gabarit, elle partait chez MyMemory (quota de 1 000 mots par
// jour) ou restait en français. Même principe que les explications côté Rust
// (crate::i18n) : un gabarit par langue, des paramètres NOMMÉS identiques dans
// les six, substitués à l'affichage. Ne jamais traduire un {paramètre}.
//
// Ordre des colonnes : [fr, en, de, nl, it, es]. Le néerlandais est celui de
// Belgique (terminologie RH belge), comme dans lang.js.
// Le HTML (<strong>, <sup>) est permis : les valeurs injectées sont déjà
// échappées ou formatées par l'appelant.

const IDX = { fr: 0, en: 1, de: 2, nl: 3, it: 4, es: 5 };

export const TEXTES = {
  // ── Droits ouverts par le mois
  'dr.resume': [
    '{pts} points de retraite complémentaire',
    '{pts} supplementary pension points',
    '{pts} Punkte Zusatzrente',
    '{pts} punten aanvullend pensioen',
    '{pts} punti di pensione complementare',
    '{pts} puntos de pensión complementaria',
  ],
  'dr.l.trim': [
    "Retraite de base : <strong>{n}/4 trimestres</strong> sur l'année à ce salaire",
    'Basic pension: <strong>{n}/4 quarters</strong> over the year at this pay',
    'Grundrente: <strong>{n}/4 Quartale</strong> im Jahr bei diesem Lohn',
    'Basispensioen: <strong>{n}/4 kwartalen</strong> over het jaar aan dit loon',
    'Pensione di base: <strong>{n}/4 trimestri</strong> nell’anno a questa retribuzione',
    'Pensión básica: <strong>{n}/4 trimestres</strong> en el año con este salario',
  ],
  'dr.l.compte': [
    'Salaire porté au compte retraite : <strong>{montant}</strong>{plafond}',
    'Pay credited to the pension account: <strong>{montant}</strong>{plafond}',
    'Dem Rentenkonto gutgeschrieben: <strong>{montant}</strong>{plafond}',
    'Op de pensioenrekening geboekt: <strong>{montant}</strong>{plafond}',
    'Retribuzione accreditata sul conto pensione: <strong>{montant}</strong>{plafond}',
    'Salario anotado en la cuenta de jubilación: <strong>{montant}</strong>{plafond}',
  ],
  'dr.l.plafond': [' (plafonné)', ' (capped)', ' (gedeckelt)', ' (begrensd)', ' (entro il massimale)', ' (con tope)'],
  'dr.l.points': [
    'Agirc-Arrco : <strong>{pts} points</strong>, soit {rente} de retraite par an',
    'Agirc-Arrco: <strong>{pts} points</strong>, i.e. {rente} of pension per year',
    'Agirc-Arrco: <strong>{pts} Punkte</strong>, also {rente} Rente pro Jahr',
    'Agirc-Arrco: <strong>{pts} punten</strong>, of {rente} pensioen per jaar',
    'Agirc-Arrco: <strong>{pts} punti</strong>, cioè {rente} di pensione all’anno',
    'Agirc-Arrco: <strong>{pts} puntos</strong>, es decir {rente} de pensión al año',
  ],
  'dr.l.cpf': [
    'CPF : <strong>{mois}</strong> ({annuel} par an, plafond {plafond}){motif}',
    'CPF (training account): <strong>{mois}</strong> ({annuel} a year, cap {plafond}){motif}',
    'CPF (Weiterbildungskonto): <strong>{mois}</strong> ({annuel} pro Jahr, Obergrenze {plafond}){motif}',
    'CPF (opleidingsrekening): <strong>{mois}</strong> ({annuel} per jaar, plafond {plafond}){motif}',
    'CPF (conto formazione): <strong>{mois}</strong> ({annuel} l’anno, tetto {plafond}){motif}',
    'CPF (cuenta de formación): <strong>{mois}</strong> ({annuel} al año, tope {plafond}){motif}',
  ],
  'dr.l.prorata': [' — au prorata, sous le mi-temps', ' — prorated, below half-time', ' — anteilig, unter halber Arbeitszeit', ' — naar rato, onder halftijds', ' — in proporzione, sotto la metà tempo', ' — a prorrata, por debajo de media jornada'],
  'dr.l.handicap': [' — majoré, travailleur handicapé', ' — increased, disabled worker', ' — erhöht, schwerbehinderter Beschäftigter', ' — verhoogd, werknemer met een handicap', ' — maggiorato, lavoratore con disabilità', ' — incrementado, trabajador con discapacidad'],
  'dr.l.esat': [' — majoré, ESAT', ' — increased, ESAT', ' — erhöht, ESAT', ' — verhoogd, ESAT', ' — maggiorato, ESAT', ' — incrementado, ESAT'],
  'dr.l.note': [
    "Ordre de grandeur sur ce seul mois : ces droits se calculent à l'année.",
    'Rough figure for this month alone: these rights are computed over the year.',
    'Größenordnung für diesen Monat allein: diese Rechte werden jährlich berechnet.',
    'Grootteorde voor deze maand alleen: deze rechten worden per jaar berekend.',
    'Ordine di grandezza per questo solo mese: questi diritti si calcolano su base annua.',
    'Orden de magnitud para este solo mes: estos derechos se calculan por año.',
  ],

  // Groupes du bloc « droits »
  'dr.g.retraite': ['Retraite', 'Pension', 'Rente', 'Pensioen', 'Pensione', 'Jubilación'],
  'dr.g.ss': ['Sécurité sociale', 'Social security', 'Sozialversicherung', 'Sociale zekerheid', 'Sicurezza sociale', 'Seguridad social'],
  'dr.g.chomage': ['Assurance chômage', 'Unemployment insurance', 'Arbeitslosenversicherung', 'Werkloosheidsverzekering', 'Assicurazione contro la disoccupazione', 'Seguro de desempleo'],
  'dr.g.cp': ['Congés payés', 'Paid leave', 'Bezahlter Urlaub', 'Betaald verlof', 'Ferie retribuite', 'Vacaciones pagadas'],
  'dr.g.formation': ['Formation', 'Training', 'Weiterbildung', 'Opleiding', 'Formazione', 'Formación'],
  'dr.l.ss.ij': [
    'Arrêt maladie : <strong>{ij} par jour</strong> d’indemnités journalières (50 % du salaire journalier{plafond})',
    'Sick leave: <strong>{ij} per day</strong> in daily allowances (50% of daily pay{plafond})',
    'Krankheit: <strong>{ij} pro Tag</strong> Krankengeld (50 % des Tageslohns{plafond})',
    'Ziekte: <strong>{ij} per dag</strong> dagvergoeding (50 % van het dagloon{plafond})',
    'Malattia: <strong>{ij} al giorno</strong> di indennità giornaliera (50 % della retribuzione giornaliera{plafond})',
    'Baja por enfermedad: <strong>{ij} al día</strong> de prestación diaria (50 % del salario diario{plafond})',
  ],
  'dr.l.ss.plafond': [', plafonné à {coeff} SMIC', ', capped at {coeff} × minimum wage', ', gedeckelt auf {coeff} × Mindestlohn', ', begrensd tot {coeff} × minimumloon', ', entro {coeff} volte il salario minimo', ', con tope de {coeff} veces el salario mínimo'],
  'dr.l.ss.ouvre': [
    'Droit ouvert à ce rythme : {h} h par mois, il en faut 150 sur 3 mois (ou {seuil} de salaire sur 6 mois)',
    'Right opened at this pace: {h} h a month, 150 h over 3 months are required (or {seuil} of pay over 6 months)',
    'Anspruch in diesem Umfang erfüllt: {h} Std. pro Monat, nötig sind 150 Std. in 3 Monaten (oder {seuil} Lohn in 6 Monaten)',
    'Recht geopend aan dit ritme: {h} u per maand, er zijn 150 u over 3 maanden nodig (of {seuil} loon over 6 maanden)',
    'Diritto aperto a questo ritmo: {h} h al mese, ne servono 150 in 3 mesi (o {seuil} di retribuzione in 6 mesi)',
    'Derecho abierto a este ritmo: {h} h al mes, se necesitan 150 h en 3 meses (o {seuil} de salario en 6 meses)',
  ],
  'dr.l.ss.ferme': [
    '<strong>Rythme insuffisant</strong> pour les indemnités : {h} h par mois, il en faut 150 sur 3 mois (ou {seuil} de salaire sur 6 mois)',
    '<strong>Not enough</strong> for daily allowances: {h} h a month, 150 h over 3 months are required (or {seuil} of pay over 6 months)',
    '<strong>Nicht ausreichend</strong> für Krankengeld: {h} Std. pro Monat, nötig sind 150 Std. in 3 Monaten (oder {seuil} Lohn in 6 Monaten)',
    '<strong>Onvoldoende</strong> voor dagvergoedingen: {h} u per maand, er zijn 150 u over 3 maanden nodig (of {seuil} loon over 6 maanden)',
    '<strong>Insufficiente</strong> per le indennità: {h} h al mese, ne servono 150 in 3 mesi (o {seuil} di retribuzione in 6 mesi)',
    '<strong>Insuficiente</strong> para las prestaciones: {h} h al mes, se necesitan 150 h en 3 meses (o {seuil} de salario en 6 meses)',
  ],
  'dr.l.ss.at': [
    'Accident du travail, maladie professionnelle : couverts dès le premier jour, sans condition de durée',
    'Work accident, occupational disease: covered from day one, with no qualifying period',
    'Arbeitsunfall, Berufskrankheit: ab dem ersten Tag versichert, ohne Wartezeit',
    'Arbeidsongeval, beroepsziekte: gedekt vanaf de eerste dag, zonder wachttijd',
    'Infortunio sul lavoro, malattia professionale: coperti dal primo giorno, senza requisiti di durata',
    'Accidente de trabajo, enfermedad profesional: cubiertos desde el primer día, sin período de carencia',
  ],
  'dr.l.ss.soins': [
    'Remboursement des soins, prestations familiales : ouverts par la résidence en France, pas par ce salaire',
    'Healthcare reimbursement, family benefits: granted by residence in France, not by this pay',
    'Erstattung von Behandlungskosten, Familienleistungen: durch den Wohnsitz in Frankreich, nicht durch diesen Lohn',
    'Terugbetaling van zorg, gezinsbijslag: geopend door verblijf in Frankrijk, niet door dit loon',
    'Rimborso delle cure, prestazioni familiari: aperti dalla residenza in Francia, non da questa retribuzione',
    'Reembolso de la asistencia sanitaria, prestaciones familiares: abiertos por la residencia en Francia, no por este salario',
  ],
  'dr.l.ch.aff': [
    'Ce mois compte <strong>{h} h</strong> sur les {req} h (ou {jours} jours) à réunir en 24 mois : {mois} mois à ce rythme ouvrent le droit',
    'This month counts <strong>{h} h</strong> towards the {req} h (or {jours} days) needed within 24 months: {mois} months at this pace open the right',
    'Dieser Monat zählt <strong>{h} Std.</strong> von den {req} Std. (oder {jours} Tagen) in 24 Monaten: {mois} Monate in diesem Umfang begründen den Anspruch',
    'Deze maand telt <strong>{h} u</strong> van de {req} u (of {jours} dagen) binnen 24 maanden: {mois} maanden aan dit ritme openen het recht',
    'Questo mese conta <strong>{h} h</strong> sulle {req} h (o {jours} giorni) da raggiungere in 24 mesi: {mois} mesi a questo ritmo aprono il diritto',
    'Este mes cuenta <strong>{h} h</strong> de las {req} h (o {jours} días) que reunir en 24 meses: {mois} meses a este ritmo abren el derecho',
  ],
  'dr.l.ch.duree': [
    'Il ajoute <strong>{j} jours</strong> d’allocation ({n} jours × {coeff})',
    'It adds <strong>{j} days</strong> of benefit ({n} days × {coeff})',
    'Er fügt <strong>{j} Tage</strong> Leistung hinzu ({n} Tage × {coeff})',
    'Ze voegt <strong>{j} dagen</strong> uitkering toe ({n} dagen × {coeff})',
    'Aggiunge <strong>{j} giorni</strong> di indennità ({n} giorni × {coeff})',
    'Añade <strong>{j} días</strong> de prestación ({n} días × {coeff})',
  ],
  'dr.l.ch.are': [
    'Allocation si ce salaire était celui de l’année : <strong>{jour} brut par jour</strong>, environ {mois} par mois{degr}',
    'Benefit if this were the pay of the whole year: <strong>{jour} gross per day</strong>, about {mois} a month{degr}',
    'Leistung, wäre dies der Lohn des ganzen Jahres: <strong>{jour} brutto pro Tag</strong>, etwa {mois} im Monat{degr}',
    'Uitkering als dit het loon van het hele jaar was: <strong>{jour} bruto per dag</strong>, ongeveer {mois} per maand{degr}',
    'Indennità se questa fosse la retribuzione dell’anno: <strong>{jour} lordi al giorno</strong>, circa {mois} al mese{degr}',
    'Prestación si este fuera el salario del año: <strong>{jour} brutos al día</strong>, unos {mois} al mes{degr}',
  ],
  'dr.l.ch.degr': [' — réduite de 30 % au 7e mois avant 55 ans', ' — cut by 30% from the 7th month under age 55', ' — ab dem 7. Monat um 30 % gekürzt (unter 55 Jahren)', ' — met 30 % verminderd vanaf de 7e maand (jonger dan 55)', ' — ridotta del 30 % dal 7° mese sotto i 55 anni', ' — reducida un 30 % a partir del 7.º mes antes de los 55 años'],
  'dr.l.ch.nd': [
    'Montant de l’allocation : barème non relevé à cette date',
    'Benefit amount: scale not recorded for this date',
    'Leistungshöhe: Tabelle für dieses Datum nicht erfasst',
    'Bedrag van de uitkering: barema voor deze datum niet opgenomen',
    'Importo dell’indennità: tabella non rilevata a questa data',
    'Importe de la prestación: baremo no registrado para esta fecha',
  ],
  'dr.l.cp': [
    '<strong>{j} jours ouvrables</strong> acquis (30 par an){reduit}',
    '<strong>{j} working days</strong> earned (30 a year){reduit}',
    '<strong>{j} Werktage</strong> erworben (30 pro Jahr){reduit}',
    '<strong>{j} werkdagen</strong> opgebouwd (30 per jaar){reduit}',
    '<strong>{j} giorni lavorativi</strong> maturati (30 all’anno){reduit}',
    '<strong>{j} días laborables</strong> adquiridos (30 al año){reduit}',
  ],
  'dr.l.cp.reduit': [' — réduits par l’absence du mois', ' — reduced by this month’s absence', ' — durch die Abwesenheit im Monat gekürzt', ' — verminderd door de afwezigheid deze maand', ' — ridotti dall’assenza del mese', ' — reducidos por la ausencia del mes'],
  'dr.l.cp.dixieme': [
    'Indemnité au moins égale au dixième du brut : {montant} pour ce mois',
    'Holiday pay at least one tenth of gross pay: {montant} for this month',
    'Urlaubsentgelt mindestens ein Zehntel des Bruttolohns: {montant} für diesen Monat',
    'Vakantiegeld minstens een tiende van het brutoloon: {montant} voor deze maand',
    'Indennità almeno pari a un decimo della retribuzione lorda: {montant} per questo mese',
    'Retribución de vacaciones de al menos una décima parte del bruto: {montant} por este mes',
  ],

  // Repères de la jauge « Rémunération »
  'jg.net': ['Net', 'Net', 'Netto', 'Netto', 'Netto', 'Neto'],
  'jg.brut': ['Brut', 'Gross', 'Brutto', 'Bruto', 'Lordo', 'Bruto'],
  'jg.super': ['Super brut', 'Total employer cost', 'Arbeitgeberkosten', 'Loonkost', 'Costo azienda', 'Coste empresa'],

  // ── Pastille « nouveau taux »
  'ev.badge': ['new : {date}', 'new: {date}', 'new: {date}', 'new: {date}', 'new: {date}', 'new: {date}'],
  'ev.titre': ['Taux modifié le {date} : {details}', 'Rate changed on {date}: {details}', 'Satz geändert am {date}: {details}', 'Tarief gewijzigd op {date}: {details}', 'Aliquota modificata il {date}: {details}', 'Tipo modificado el {date}: {details}'],
  'ev.sal': ['part salarié {a} → {b}', 'employee share {a} → {b}', 'Arbeitnehmeranteil {a} → {b}', 'werknemersaandeel {a} → {b}', 'quota dipendente {a} → {b}', 'parte del trabajador {a} → {b}'],
  'ev.pat': ['part patronale {a} → {b}', 'employer share {a} → {b}', 'Arbeitgeberanteil {a} → {b}', 'werkgeversaandeel {a} → {b}', 'quota datore {a} → {b}', 'parte de la empresa {a} → {b}'],

  // ── Alertes (code émis par calculs/alertes.rs)
  'al.smic_complement.titre': ['Complément différentiel SMIC ajouté', 'Minimum wage (SMIC) top-up added', 'Differenzausgleich zum Mindestlohn (SMIC) hinzugefügt', 'Aanvulling tot het minimumloon (SMIC) toegevoegd', 'Integrazione al salario minimo (SMIC) aggiunta', 'Complemento hasta el salario mínimo (SMIC) añadido'],
  'al.smic_complement.texte': [
    "La rémunération comparée au SMIC ({retenu} €, soit {taux_h} € de l'heure pour {heures} heures) reste sous le minimum de {minimum} € bruts pour ce temps de travail (SMIC horaire : {smic_h} €). Un complément différentiel de {complement} € est ajouté au brut. N'entrent pas dans la comparaison : {ecartes}. Seuls quelques cas échappent au SMIC (apprentis, jeunes de moins de 18 ans avec abattement), que le simulateur ne modélise pas.",
    'Pay compared with the minimum wage (€{retenu}, i.e. €{taux_h} per hour for {heures} hours) stays below the minimum of €{minimum} gross for this working time (hourly SMIC: €{smic_h}). A top-up of €{complement} is added to gross pay. Not counted in the comparison: {ecartes}. Only a few cases are exempt from the SMIC (apprentices, under-18s with a reduction), which the simulator does not model.',
    'Die mit dem Mindestlohn verglichene Vergütung ({retenu} €, also {taux_h} € pro Stunde bei {heures} Stunden) liegt unter dem Minimum von {minimum} € brutto für diese Arbeitszeit (SMIC pro Stunde: {smic_h} €). Ein Differenzausgleich von {complement} € wird dem Bruttolohn hinzugefügt. Nicht in den Vergleich einbezogen: {ecartes}. Nur wenige Fälle sind vom SMIC ausgenommen (Auszubildende, unter 18-Jährige mit Abschlag); der Simulator bildet sie nicht ab.',
    'Het met het minimumloon vergeleken loon ({retenu} €, d.w.z. {taux_h} € per uur voor {heures} uur) blijft onder het minimum van {minimum} € bruto voor deze arbeidsduur (SMIC per uur: {smic_h} €). Een aanvulling van {complement} € wordt bij het brutoloon geteld. Niet meegeteld in de vergelijking: {ecartes}. Slechts enkele gevallen vallen buiten het SMIC (leerlingen, jongeren onder 18 met vermindering); de simulator modelleert ze niet.',
    'La retribuzione confrontata con il salario minimo ({retenu} €, ossia {taux_h} € l’ora per {heures} ore) resta sotto il minimo di {minimum} € lordi per questo orario (SMIC orario: {smic_h} €). Un’integrazione di {complement} € è aggiunta al lordo. Non rientrano nel confronto: {ecartes}. Solo pochi casi sono esclusi dallo SMIC (apprendisti, minori di 18 anni con riduzione), non modellati dal simulatore.',
    'La remuneración comparada con el salario mínimo ({retenu} €, es decir {taux_h} € por hora para {heures} horas) queda por debajo del mínimo de {minimum} € brutos para esta jornada (SMIC por hora: {smic_h} €). Se añade al bruto un complemento de {complement} €. No entran en la comparación: {ecartes}. Solo unos pocos casos quedan fuera del SMIC (aprendices, menores de 18 años con reducción), que el simulador no modela.',
  ],
  'al.smic_primes.titre': ['SMIC atteint grâce aux primes', 'Minimum wage (SMIC) reached thanks to bonuses', 'Mindestlohn (SMIC) dank Prämien erreicht', 'Minimumloon (SMIC) bereikt dankzij premies', 'Salario minimo (SMIC) raggiunto grazie ai premi', 'Salario mínimo (SMIC) alcanzado gracias a las primas'],
  'al.smic_primes.texte': [
    "Le salaire de base ({base} €) est sous le SMIC de ce temps de travail ({minimum} €), mais les primes liées à la productivité et les avantages en nature entrent dans la comparaison : {retenu} € au total, pas de complément.",
    'Base salary (€{base}) is below the minimum wage for this working time (€{minimum}), but productivity bonuses and benefits in kind count in the comparison: €{retenu} in total, no top-up.',
    'Das Grundgehalt ({base} €) liegt unter dem Mindestlohn für diese Arbeitszeit ({minimum} €), aber Leistungsprämien und Sachbezüge zählen beim Vergleich mit: insgesamt {retenu} €, kein Ausgleich.',
    'Het basisloon ({base} €) ligt onder het minimumloon voor deze arbeidsduur ({minimum} €), maar productiviteitspremies en voordelen in natura tellen mee: in totaal {retenu} €, geen aanvulling.',
    'La retribuzione base ({base} €) è sotto il salario minimo per questo orario ({minimum} €), ma i premi di produttività e i fringe benefit rientrano nel confronto: {retenu} € in tutto, nessuna integrazione.',
    'El salario base ({base} €) está por debajo del salario mínimo para esta jornada ({minimum} €), pero las primas de productividad y las retribuciones en especie entran en la comparación: {retenu} € en total, sin complemento.',
  ],
  'al.partiel.titre': ['Temps partiel sous la durée minimale', 'Part-time below the minimum duration', 'Teilzeit unter der Mindestdauer', 'Deeltijd onder de minimale duur', 'Part-time sotto la durata minima', 'Jornada parcial por debajo de la duración mínima'],
  'al.partiel.texte': [
    "{hebdo} heures par semaine, sous la durée minimale de {min_hebdo} heures. C'est possible sur demande écrite et motivée du salarié, pour un étudiant de moins de 26 ans, ou si un accord de branche fixe une durée inférieure.",
    '{hebdo} hours a week, below the minimum of {min_hebdo} hours. This is allowed at the employee’s written, reasoned request, for a student under 26, or if a sector agreement sets a lower duration.',
    '{hebdo} Stunden pro Woche, unter der Mindestdauer von {min_hebdo} Stunden. Zulässig auf schriftlichen, begründeten Antrag des Arbeitnehmers, für Studierende unter 26 Jahren oder wenn ein Branchenabkommen eine kürzere Dauer vorsieht.',
    '{hebdo} uur per week, onder de minimale duur van {min_hebdo} uur. Dat kan op schriftelijk en gemotiveerd verzoek van de werknemer, voor een student jonger dan 26, of als een sectorakkoord een kortere duur vastlegt.',
    '{hebdo} ore a settimana, sotto la durata minima di {min_hebdo} ore. È possibile su richiesta scritta e motivata del dipendente, per uno studente sotto i 26 anni, o se un accordo di settore fissa una durata inferiore.',
    '{hebdo} horas semanales, por debajo de la duración mínima de {min_hebdo} horas. Es posible a petición escrita y motivada del trabajador, para un estudiante menor de 26 años, o si un convenio sectorial fija una duración inferior.',
  ],
  'al.rel_tiers.titre': ['Heures complémentaires au-delà du tiers', 'Additional hours beyond one third', 'Mehrstunden über ein Drittel hinaus', 'Meeruren boven een derde', 'Ore supplementari oltre un terzo', 'Horas complementarias más allá de un tercio'],
  'al.rel_tiers.texte': [
    "Semaine(s) {semaines} : heures complémentaires au-delà du tiers de l'horaire du contrat ({tiers} h). Aucun accord ne permet d'aller au-delà ; elles sont comptées à +25 %.",
    'Week(s) {semaines}: additional hours beyond one third of the contractual schedule ({tiers} h). No agreement may allow more; they are counted at +25%.',
    'Woche(n) {semaines}: Mehrstunden über ein Drittel der vertraglichen Arbeitszeit ({tiers} Std.) hinaus. Keine Vereinbarung erlaubt mehr; sie werden mit +25 % gezählt.',
    'Week/weken {semaines}: meeruren boven een derde van de contractuele arbeidsduur ({tiers} u). Geen akkoord staat meer toe; ze tellen tegen +25 %.',
    "Settimana/e {semaines}: ore supplementari oltre un terzo dell'orario contrattuale ({tiers} h). Nessun accordo consente di più; sono conteggiate al +25 %.",
    'Semana(s) {semaines}: horas complementarias más allá de un tercio de la jornada del contrato ({tiers} h). Ningún convenio permite superarlo; se computan al +25 %.',
  ],
  'al.rel_dixieme.titre': ['Heures complémentaires au-delà du dixième', 'Additional hours beyond one tenth', 'Mehrstunden über ein Zehntel hinaus', 'Meeruren boven een tiende', 'Ore supplementari oltre un decimo', 'Horas complementarias más allá de una décima parte'],
  'al.rel_dixieme.texte': [
    "Semaine(s) {semaines} : heures complémentaires au-delà du dixième de l'horaire du contrat ({dixieme} h), payées à +25 %. Sans accord collectif qui le prévoit, le dixième est un plafond.",
    'Week(s) {semaines}: additional hours beyond one tenth of the contractual schedule ({dixieme} h), paid at +25%. Unless a collective agreement provides otherwise, one tenth is a ceiling.',
    'Woche(n) {semaines}: Mehrstunden über ein Zehntel der vertraglichen Arbeitszeit ({dixieme} Std.) hinaus, mit +25 % vergütet. Ohne Kollektivvereinbarung ist das Zehntel eine Obergrenze.',
    'Week/weken {semaines}: meeruren boven een tiende van de contractuele arbeidsduur ({dixieme} u), betaald tegen +25 %. Zonder collectief akkoord is een tiende een maximum.',
    "Settimana/e {semaines}: ore supplementari oltre un decimo dell'orario contrattuale ({dixieme} h), pagate al +25 %. Senza un accordo collettivo che lo preveda, il decimo è un tetto.",
    'Semana(s) {semaines}: horas complementarias más allá de una décima parte de la jornada del contrato ({dixieme} h), pagadas al +25 %. Sin convenio colectivo que lo prevea, la décima parte es un tope.',
  ],
  'al.rel_legale.titre': ['Temps partiel porté à la durée légale', 'Part-time brought up to the legal duration', 'Teilzeit bis zur gesetzlichen Dauer', 'Deeltijd tot de wettelijke duur', 'Part-time portato alla durata legale', 'Jornada parcial elevada a la duración legal'],
  'al.rel_legale.texte': [
    "Semaine(s) {semaines} : les heures complémentaires portent la durée du travail à 35 heures ou plus. La loi l'interdit.",
    'Week(s) {semaines}: additional hours bring working time to 35 hours or more. The law forbids it.',
    'Woche(n) {semaines}: Die Mehrstunden bringen die Arbeitszeit auf 35 Stunden oder mehr. Das Gesetz verbietet es.',
    'Week/weken {semaines}: de meeruren brengen de arbeidsduur op 35 uur of meer. De wet verbiedt dat.',
    'Settimana/e {semaines}: le ore supplementari portano la durata del lavoro a 35 ore o più. La legge lo vieta.',
    'Semana(s) {semaines}: las horas complementarias elevan la jornada a 35 horas o más. La ley lo prohíbe.',
  ],
  'al.rel_sous.titre': ["Semaine sous l'horaire du contrat", 'Week below the contractual schedule', 'Woche unter der vertraglichen Arbeitszeit', 'Week onder de contractuele arbeidsduur', "Settimana sotto l'orario contrattuale", 'Semana por debajo de la jornada del contrato'],
  'al.rel_sous.texte': [
    "Semaine(s) {semaines} : moins que l'horaire du contrat ({horaire} h). Le relevé ne retranche rien : une heure non travaillée est une absence, à saisir comme telle.",
    'Week(s) {semaines}: less than the contractual schedule ({horaire} h). The timesheet deducts nothing: an hour not worked is an absence, to be entered as such.',
    'Woche(n) {semaines}: weniger als die vertragliche Arbeitszeit ({horaire} Std.). Der Stundennachweis zieht nichts ab: Eine nicht geleistete Stunde ist eine Abwesenheit und als solche zu erfassen.',
    'Week/weken {semaines}: minder dan de contractuele arbeidsduur ({horaire} u). Het urenoverzicht trekt niets af: een niet-gewerkt uur is een afwezigheid, als zodanig in te voeren.',
    "Settimana/e {semaines}: meno dell'orario contrattuale ({horaire} h). Il foglio ore non detrae nulla: un'ora non lavorata è un'assenza, da inserire come tale.",
    'Semana(s) {semaines}: menos que la jornada del contrato ({horaire} h). El registro no descuenta nada: una hora no trabajada es una ausencia, que se introduce como tal.',
  ],
  'al.ferie_date.titre': ['Date non fériée', 'Not a public holiday', 'Kein Feiertag', 'Geen feestdag', 'Data non festiva', 'Fecha no festiva'],
  'al.ferie_date.texte': [
    "Le {date} n'est pas un jour férié : rien n'est payé à ce titre.",
    '{date} is not a public holiday: nothing is paid on that basis.',
    'Der {date} ist kein Feiertag: Dafür wird nichts gezahlt.',
    '{date} is geen feestdag: daarvoor wordt niets betaald.',
    'Il {date} non è un giorno festivo: a questo titolo non si paga nulla.',
    'El {date} no es festivo: no se paga nada por ese concepto.',
  ],
  'al.ferie_sans_maj.titre': ['Férié travaillé sans majoration', 'Public holiday worked without premium', 'Feiertagsarbeit ohne Zuschlag', 'Gewerkte feestdag zonder toeslag', 'Festivo lavorato senza maggiorazione', 'Festivo trabajado sin recargo'],
  'al.ferie_sans_maj.texte': [
    "Travailler le {nom} n'ouvre droit à aucune majoration légale : seul le 1er mai est payé double. Un accord collectif peut en prévoir une ; saisissez son taux.",
    'Working on {nom} carries no statutory premium: only 1 May is paid double. A collective agreement may provide one; enter its rate.',
    'Arbeit am {nom} begründet keinen gesetzlichen Zuschlag: Nur der 1. Mai wird doppelt bezahlt. Eine Kollektivvereinbarung kann einen vorsehen; geben Sie den Satz ein.',
    'Werken op {nom} geeft geen recht op een wettelijke toeslag: alleen 1 mei wordt dubbel betaald. Een collectief akkoord kan er een voorzien; vul het percentage in.',
    'Lavorare il {nom} non dà diritto ad alcuna maggiorazione di legge: solo il 1° maggio è pagato doppio. Un accordo collettivo può prevederne una; inseritene il tasso.',
    'Trabajar el {nom} no da derecho a ningún recargo legal: solo el 1 de mayo se paga doble. Un convenio colectivo puede preverlo; introduzca su porcentaje.',
  ],
  'al.fj_sans_jours.titre': ["Forfait jours sans nombre de jours", "Day-based package without a number of days", "Jahrespauschale in Tagen ohne Tagesanzahl", "Dagenforfait zonder aantal dagen", "Forfait a giornate senza numero di giorni", "Forfait en días sin número de días"],
  'al.fj_sans_jours.texte': [
    "La convention de forfait doit fixer le nombre de jours travaillés dans l'année : saisissez-le (218 au plus).",
    "The package agreement must set the number of days worked in the year: enter it (218 at most).",
    "Die Pauschalvereinbarung muss die Zahl der Arbeitstage im Jahr festlegen: Geben Sie sie ein (höchstens 218).",
    "De forfaitovereenkomst moet het aantal gewerkte dagen per jaar vastleggen: vul het in (hoogstens 218).",
    "La convenzione di forfait deve fissare il numero di giorni lavorati nell'anno: inseritelo (al massimo 218).",
    "El pacto de forfait debe fijar el número de días trabajados en el año: introdúzcalo (218 como máximo).",
  ],
  'al.fj_218.titre': ["Forfait au-delà de 218 jours", "Package above 218 days", "Pauschale über 218 Tage", "Forfait boven 218 dagen", "Forfait oltre 218 giorni", "Forfait por encima de 218 días"],
  'al.fj_218.texte': [
    "Le forfait compte {jours} jours : la loi le limite à {max} jours. Les jours au-delà ne se travaillent que par renonciation à des jours de repos, avec majoration.",
    "The package counts {jours} days: the law caps it at {max} days. Days beyond that are worked only by giving up rest days, with a premium.",
    "Die Pauschale umfasst {jours} Tage: Das Gesetz begrenzt sie auf {max} Tage. Darüber hinaus wird nur durch Verzicht auf Ruhetage gearbeitet, mit Zuschlag.",
    "Het forfait telt {jours} dagen: de wet beperkt het tot {max} dagen. Dagen daarboven worden alleen gewerkt door afstand te doen van rustdagen, met toeslag.",
    "Il forfait conta {jours} giorni: la legge lo limita a {max} giorni. I giorni oltre si lavorano solo rinunciando a giorni di riposo, con maggiorazione.",
    "El forfait cuenta {jours} días: la ley lo limita a {max} días. Los días adicionales solo se trabajan renunciando a días de descanso, con recargo.",
  ],
  'al.fj_235.titre': ["Plus de 235 jours travaillés", "More than 235 days worked", "Mehr als 235 Arbeitstage", "Meer dan 235 gewerkte dagen", "Più di 235 giorni lavorati", "Más de 235 días trabajados"],
  'al.fj_235.texte': [
    "Forfait de {jours} jours et {rachetes} jour(s) racheté(s) ce mois : au moins {total} jours travaillés dans l'année. À défaut d'accord collectif fixant un autre maximum, la limite est de {max} jours.",
    "Package of {jours} days and {rachetes} rest day(s) bought back this month: at least {total} days worked in the year. Unless a collective agreement sets another maximum, the limit is {max} days.",
    "Pauschale von {jours} Tagen und {rachetes} diesen Monat abgekaufte(r) Ruhetag(e): mindestens {total} Arbeitstage im Jahr. Ohne Kollektivvereinbarung mit anderem Höchstwert liegt die Grenze bei {max} Tagen.",
    "Forfait van {jours} dagen en {rachetes} deze maand teruggekochte rustdag(en): minstens {total} gewerkte dagen per jaar. Zonder collectief akkoord met een ander maximum is de grens {max} dagen.",
    "Forfait di {jours} giorni e {rachetes} giorno/i di riposo riscattato/i questo mese: almeno {total} giorni lavorati nell'anno. In assenza di accordo collettivo che fissi un altro massimo, il limite è di {max} giorni.",
    "Forfait de {jours} días y {rachetes} día(s) de descanso recomprado(s) este mes: al menos {total} días trabajados en el año. Salvo convenio colectivo que fije otro máximo, el límite es de {max} días.",
  ],
  'al.fj_maj.titre': ["Majoration du rachat sous 10 %", "Buy-back premium below 10%", "Rückkaufzuschlag unter 10 %", "Terugkooptoeslag onder 10 %", "Maggiorazione del riscatto sotto il 10 %", "Recargo de la recompra inferior al 10 %"],
  'al.fj_maj.texte': [
    "Les jours de repos rachetés sont majorés de {taux} % : la loi impose au moins {min} %. Le bulletin applique le taux saisi.",
    "Bought-back rest days carry a {taux}% premium: the law requires at least {min}%. The payslip applies the rate entered.",
    "Abgekaufte Ruhetage werden mit {taux} % bezuschlagt: Das Gesetz verlangt mindestens {min} %. Die Abrechnung wendet den eingegebenen Satz an.",
    "Teruggekochte rustdagen krijgen {taux} % toeslag: de wet eist minstens {min} %. De loonstrook past het ingevoerde percentage toe.",
    "I giorni di riposo riscattati sono maggiorati del {taux} %: la legge impone almeno il {min} %. La busta paga applica il tasso inserito.",
    "Los días de descanso recomprados llevan un recargo del {taux} %: la ley exige al menos el {min} %. La nómina aplica el porcentaje introducido.",
  ],
  'al.fj_maj_defaut.titre': ["Rachat majoré au minimum légal", "Buy-back at the statutory minimum premium", "Rückkauf mit gesetzlichem Mindestzuschlag", "Terugkoop met wettelijke minimumtoeslag", "Riscatto con maggiorazione minima di legge", "Recompra con el recargo mínimo legal"],
  'al.fj_maj_defaut.texte': [
    "Aucun taux saisi : le rachat est majoré de {min} %, minimum légal. L'avenant écrit, valable pour l'année en cours, peut fixer davantage.",
    "No rate entered: the buy-back carries a {min}% premium, the statutory minimum. The written amendment, valid for the current year, may set more.",
    "Kein Satz eingegeben: Der Rückkauf wird mit {min} % bezuschlagt, dem gesetzlichen Minimum. Der schriftliche Nachtrag für das laufende Jahr kann mehr festlegen.",
    "Geen percentage ingevoerd: de terugkoop krijgt {min} % toeslag, het wettelijk minimum. Het schriftelijke aanhangsel, geldig voor het lopende jaar, kan meer vastleggen.",
    "Nessun tasso inserito: il riscatto è maggiorato del {min} %, minimo di legge. L'addendum scritto, valido per l'anno in corso, può fissare di più.",
    "Ningún porcentaje introducido: la recompra lleva un recargo del {min} %, mínimo legal. La adenda escrita, válida para el año en curso, puede fijar más.",
  ],
  'al.fj_valeur.titre': ["Valeur de la journée : méthode d'usage", "Value of a day: customary method", "Wert eines Tages: übliche Methode", "Waarde van een dag: gebruikelijke methode", "Valore della giornata: metodo d’uso", "Valor del día: método habitual"],
  'al.fj_valeur.texte': [
    "La loi ne dit pas comment valoriser une journée rachetée. Le simulateur prend le salaire de base mensuel × 12 ÷ nombre de jours du forfait ; l'accord ou l'avenant peut en retenir une autre : saisissez alors la valeur.",
    "The law does not say how to value a bought-back day. The simulator takes monthly base salary × 12 ÷ number of days in the package; the agreement or amendment may use another method: enter the value then.",
    "Das Gesetz sagt nicht, wie ein abgekaufter Tag zu bewerten ist. Der Simulator nimmt das monatliche Grundgehalt × 12 ÷ Tage der Pauschale; Vereinbarung oder Nachtrag können anders rechnen: Geben Sie dann den Wert ein.",
    "De wet zegt niet hoe een teruggekochte dag wordt gewaardeerd. De simulator neemt het maandelijkse basisloon × 12 ÷ aantal dagen van het forfait; het akkoord of aanhangsel kan anders rekenen: vul dan de waarde in.",
    "La legge non dice come valorizzare una giornata riscattata. Il simulatore prende lo stipendio base mensile × 12 ÷ numero di giorni del forfait; l'accordo o l'addendum può adottare un altro metodo: inserite allora il valore.",
    "La ley no dice cómo valorar un día recomprado. El simulador toma el salario base mensual × 12 ÷ número de días del forfait; el convenio o la adenda pueden usar otro método: introduzca entonces el valor.",
  ],
  'al.fj_heures.titre': ["Heures écartées", "Hours disregarded", "Stunden nicht berücksichtigt", "Uren buiten beschouwing", "Ore escluse", "Horas descartadas"],
  'al.fj_heures.texte': [
    "Un salarié en forfait jours n'est soumis ni à la durée légale hebdomadaire ni aux durées maximales : les heures supplémentaires, complémentaires ou le relevé saisis ne sont pas payés.",
    "An employee on a day-based package is subject neither to the statutory weekly hours nor to maximum hours: overtime, additional hours or timesheet entered are not paid.",
    "Ein Arbeitnehmer mit Tagespauschale unterliegt weder der gesetzlichen Wochenarbeitszeit noch den Höchstarbeitszeiten: Eingegebene Überstunden, Mehrstunden oder Stundenzettel werden nicht bezahlt.",
    "Een werknemer met een dagenforfait valt niet onder de wettelijke wekelijkse arbeidsduur noch onder de maximale arbeidsduur: ingevoerde overuren, meeruren of urenstaat worden niet betaald.",
    "Un dipendente a forfait giornaliero non è soggetto né alla durata legale settimanale né alle durate massime: le ore straordinarie, supplementari o il prospetto inseriti non sono pagati.",
    "Un trabajador con forfait en días no está sujeto ni a la jornada legal semanal ni a las jornadas máximas: las horas extraordinarias, complementarias o el registro introducidos no se pagan.",
  ],
  'al.fj_partiel.titre': ["Forfait jours et temps partiel", "Day-based package and part time", "Tagespauschale und Teilzeit", "Dagenforfait en deeltijd", "Forfait a giornate e tempo parziale", "Forfait en días y tiempo parcial"],
  'al.fj_partiel.texte': [
    "Le temps partiel ne s'applique pas au forfait jours : un forfait réduit se règle par le nombre de jours de la convention. La quotité saisie reste prise en compte par le reste du calcul (SMIC, plafond).",
    "Part time does not apply to a day-based package: a reduced package is set by the number of days in the agreement. The working-time ratio entered is still used by the rest of the calculation (minimum wage, ceiling).",
    "Teilzeit gilt nicht für die Tagespauschale: Eine reduzierte Pauschale ergibt sich aus der Tagesanzahl der Vereinbarung. Der eingegebene Beschäftigungsgrad wird im übrigen Rechnen weiter berücksichtigt (Mindestlohn, Beitragsgrenze).",
    "Deeltijd is niet van toepassing op een dagenforfait: een verminderd forfait wordt geregeld via het aantal dagen van de overeenkomst. Het ingevoerde percentage blijft meetellen in de rest van de berekening (minimumloon, plafond).",
    "Il tempo parziale non si applica al forfait a giornate: un forfait ridotto si regola con il numero di giorni della convenzione. La percentuale inserita resta considerata nel resto del calcolo (salario minimo, massimale).",
    "El tiempo parcial no se aplica al forfait en días: un forfait reducido se fija por el número de días del pacto. El porcentaje introducido sigue contando en el resto del cálculo (salario mínimo, tope).",
  ],
  'al.fj_absence.titre': ["Absence en forfait jours : salaire journalier d'usage", "Absence on a day-based package: customary daily salary", "Abwesenheit bei Tagespauschale: üblicher Tageslohn", "Afwezigheid bij dagenforfait: gebruikelijk dagloon", "Assenza a forfait giornaliero: retribuzione giornaliera d'uso", "Ausencia en forfait en días: salario diario habitual"],
  'al.fj_absence.texte': [
    "Chaque jour ouvré d'absence est retenu au salaire mensuel × 12 ÷ {total} jours payés ({jours} jours du forfait + {cp} jours de congés + {feries} fériés tombant en semaine en {annee}). La loi renvoie cette règle à l'accord collectif : la méthode est d'usage, celle de votre accord peut différer.",
    "Each working day of absence is deducted at monthly salary × 12 ÷ {total} paid days ({jours} package days + {cp} days of leave + {feries} public holidays falling on weekdays in {annee}). The law leaves this rule to the collective agreement: the method is customary, yours may differ.",
    "Jeder abwesende Werktag wird mit Monatsgehalt × 12 ÷ {total} bezahlten Tagen abgezogen ({jours} Pauschaltage + {cp} Urlaubstage + {feries} Feiertage an Wochentagen in {annee}). Das Gesetz überlässt diese Regel der Kollektivvereinbarung: Die Methode ist üblich, Ihre kann abweichen.",
    "Elke afwezige werkdag wordt ingehouden tegen maandloon × 12 ÷ {total} betaalde dagen ({jours} forfaitdagen + {cp} verlofdagen + {feries} feestdagen op weekdagen in {annee}). De wet laat deze regel over aan het collectief akkoord: de methode is gebruikelijk, die van uw akkoord kan afwijken.",
    "Ogni giorno lavorativo di assenza è trattenuto allo stipendio mensile × 12 ÷ {total} giorni pagati ({jours} giorni del forfait + {cp} giorni di ferie + {feries} festivi cadenti in settimana nel {annee}). La legge rinvia questa regola all'accordo collettivo: il metodo è d'uso, quello del vostro accordo può differire.",
    "Cada día laborable de ausencia se descuenta a salario mensual × 12 ÷ {total} días pagados ({jours} días del forfait + {cp} días de vacaciones + {feries} festivos en día laborable en {annee}). La ley remite esta regla al convenio colectivo: el método es habitual, el de su convenio puede diferir.",
  ],
  'al.ast_sans.titre': ["Astreinte sans contrepartie", "On-call duty without compensation", "Rufbereitschaft ohne Ausgleich", "Wachtdienst zonder compensatie", "Reperibilità senza compenso", "Guardia localizable sin compensación"],
  'al.ast_sans.texte': [
    "La période d'astreinte ouvre droit à une contrepartie, financière ou en repos, fixée par l'accord collectif ou, à défaut, par l'employeur après avis du CSE. Saisissez-la.",
    "An on-call period entitles the employee to compensation, financial or as rest, set by the collective agreement or, failing that, by the employer after consulting the works council. Enter it.",
    "Die Rufbereitschaft begründet einen Ausgleich in Geld oder Freizeit, festgelegt durch Kollektivvereinbarung oder, ersatzweise, durch den Arbeitgeber nach Anhörung des Betriebsrats (CSE). Geben Sie ihn ein.",
    "Een wachtdienstperiode geeft recht op een compensatie, financieel of in rust, vastgelegd in het collectief akkoord of, bij gebrek daaraan, door de werkgever na advies van de ondernemingsraad (CSE). Vul ze in.",
    "Il periodo di reperibilità dà diritto a un compenso, economico o in riposo, fissato dall'accordo collettivo o, in mancanza, dal datore di lavoro sentito il comitato (CSE). Inseritelo.",
    "El periodo de guardia da derecho a una compensación, económica o en descanso, fijada por el convenio colectivo o, en su defecto, por el empleador previa consulta al comité (CSE). Introdúzcala.",
  ],
  'al.ast_releve.titre': ["Interventions sans relevé d'heures", "Call-outs without a timesheet", "Einsätze ohne Stundenzettel", "Interventies zonder urenstaat", "Interventi senza prospetto ore", "Intervenciones sin registro de horas"],
  'al.ast_releve.texte': [
    "Les interventions sont du travail effectif, décompté dans leur semaine. Faute de relevé, chaque semaine d'intervention est prise à l'horaire du contrat plus l'intervention ; saisissez un relevé d'heures si la semaine a été différente.",
    "Call-outs are actual working time, counted in their week. Without a timesheet, each call-out week is taken as contract hours plus the call-out; enter a timesheet if the week was different.",
    "Einsätze sind tatsächliche Arbeitszeit und zählen in ihrer Woche. Ohne Stundenzettel wird jede Einsatzwoche mit der vertraglichen Arbeitszeit plus Einsatz angesetzt; geben Sie einen Stundenzettel ein, wenn die Woche anders war.",
    "Interventies zijn effectieve arbeidstijd, meegeteld in hun week. Zonder urenstaat wordt elke interventieweek genomen als contracturen plus interventie; vul een urenstaat in als de week anders was.",
    "Gli interventi sono lavoro effettivo, conteggiato nella loro settimana. In assenza di prospetto, ogni settimana di intervento è presa all'orario del contratto più l'intervento; inserite un prospetto ore se la settimana è stata diversa.",
    "Las intervenciones son tiempo de trabajo efectivo, contado en su semana. Sin registro, cada semana de intervención se toma como el horario del contrato más la intervención; introduzca un registro de horas si la semana fue distinta.",
  ],
  'al.ast_forfait.titre': ["Interventions en forfait jours", "Call-outs on a day-based package", "Einsätze bei Tagespauschale", "Interventies bij dagenforfait", "Interventi a forfait giornaliero", "Intervenciones en forfait en días"],
  'al.ast_forfait.texte': [
    "En forfait jours, il n'y a pas d'heures supplémentaires : les interventions ne sont pas payées en heures. Seule la contrepartie de l'astreinte s'ajoute au salaire.",
    "On a day-based package there is no overtime: call-outs are not paid as hours. Only the on-call compensation is added to pay.",
    "Bei Tagespauschale gibt es keine Überstunden: Einsätze werden nicht als Stunden bezahlt. Nur der Ausgleich der Rufbereitschaft kommt zum Gehalt hinzu.",
    "Bij een dagenforfait zijn er geen overuren: interventies worden niet als uren betaald. Alleen de wachtdienstcompensatie komt bij het loon.",
    "A forfait giornaliero non ci sono straordinari: gli interventi non sono pagati a ore. Solo il compenso della reperibilità si aggiunge alla retribuzione.",
    "En forfait en días no hay horas extraordinarias: las intervenciones no se pagan por horas. Solo la compensación de la guardia se añade al salario.",
  ],
  'al.ast_non_placee.titre': ["Interventions non payées", "Call-outs not paid", "Einsätze nicht bezahlt", "Interventies niet betaald", "Interventi non pagati", "Intervenciones no pagadas"],
  'al.ast_non_placee.texte': [
    "Des heures supplémentaires sont saisies par taux, sans relevé : le simulateur ne sait pas dans quelle semaine tombent les interventions, donc à quel taux les payer. Saisissez un relevé d'heures (les interventions s'y ajoutent) ou ajoutez-les vous-même aux heures par taux.",
    "Overtime is entered by rate, without a timesheet: the simulator does not know which week the call-outs fall in, hence at what rate to pay them. Enter a timesheet (call-outs are added to it) or add them yourself to the hours by rate.",
    "Überstunden sind nach Satz eingegeben, ohne Stundenzettel: Der Simulator weiß nicht, in welche Woche die Einsätze fallen, also zu welchem Satz sie zu bezahlen sind. Geben Sie einen Stundenzettel ein (die Einsätze werden addiert) oder fügen Sie sie selbst den Stunden nach Satz hinzu.",
    "Overuren zijn per percentage ingevoerd, zonder urenstaat: de simulator weet niet in welke week de interventies vallen, dus tegen welk percentage ze te betalen. Vul een urenstaat in (de interventies worden toegevoegd) of tel ze zelf bij de uren per percentage.",
    "Gli straordinari sono inseriti per tasso, senza prospetto: il simulatore non sa in quale settimana cadono gli interventi, quindi a quale tasso pagarli. Inserite un prospetto ore (gli interventi vi si aggiungono) o aggiungeteli voi alle ore per tasso.",
    "Las horas extraordinarias se han introducido por porcentaje, sin registro: el simulador no sabe en qué semana caen las intervenciones, ni por tanto a qué porcentaje pagarlas. Introduzca un registro de horas (se le suman las intervenciones) o añádalas usted a las horas por porcentaje.",
  ],
  'al.amen_forfait.titre': ["Aménagement ignoré en forfait jours", "Arrangement ignored on a day-based package", "Arbeitszeitmodell bei Tagespauschale ignoriert", "Regeling genegeerd bij dagenforfait", "Modulazione ignorata a forfait giornaliero", "Distribución ignorada en forfait en días"],
  'al.amen_forfait.texte': [
    "Un salarié en forfait jours n'a pas de décompte en heures : l'aménagement sur plusieurs semaines ne s'applique pas.",
    "An employee on a day-based package has no hour count: the multi-week arrangement does not apply.",
    "Ein Arbeitnehmer mit Tagespauschale hat keine Stundenzählung: Das mehrwöchige Arbeitszeitmodell gilt nicht.",
    "Een werknemer met dagenforfait heeft geen urentelling: de regeling over meerdere weken geldt niet.",
    "Un dipendente a forfait giornaliero non ha un conteggio in ore: la modulazione su più settimane non si applica.",
    "Un trabajador con forfait en días no tiene cómputo en horas: la distribución en varias semanas no se aplica.",
  ],
  'al.amen_partiel.titre': ["Aménagement non simulé à temps partiel", "Arrangement not simulated for part time", "Arbeitszeitmodell bei Teilzeit nicht simuliert", "Regeling niet gesimuleerd bij deeltijd", "Modulazione non simulata a tempo parziale", "Distribución no simulada a tiempo parcial"],
  'al.amen_partiel.texte': [
    "Le simulateur ne décompte l'aménagement sur plusieurs semaines que pour un temps plein. Pour un temps partiel, ses modalités relèvent de l'accord ; la saisie est ignorée.",
    "The simulator counts the multi-week arrangement for full time only. For part time its terms are set by the agreement; the entry is ignored.",
    "Der Simulator zählt das mehrwöchige Modell nur bei Vollzeit. Bei Teilzeit regelt die Vereinbarung die Einzelheiten; die Eingabe wird ignoriert.",
    "De simulator telt de regeling over meerdere weken alleen bij voltijd. Bij deeltijd regelt het akkoord de modaliteiten; de invoer wordt genegeerd.",
    "Il simulatore conteggia la modulazione su più settimane solo a tempo pieno. A tempo parziale le modalità dipendono dall'accordo; l'inserimento è ignorato.",
    "El simulador solo computa la distribución en varias semanas a tiempo completo. A tiempo parcial, sus modalidades dependen del convenio; la entrada se ignora.",
  ],
  'al.amen_remplace.titre': ["Heures remplacées par l'aménagement", "Hours replaced by the arrangement", "Stunden durch das Arbeitszeitmodell ersetzt", "Uren vervangen door de regeling", "Ore sostituite dalla modulazione", "Horas sustituidas por la distribución"],
  'al.amen_remplace.texte': [
    "Avec un aménagement sur plusieurs semaines, les heures supplémentaires se décomptent sur la période : le relevé hebdomadaire et les heures saisies par taux ne sont pas pris en compte.",
    "With a multi-week arrangement, overtime is counted over the period: the weekly timesheet and hours entered by rate are not used.",
    "Bei einem mehrwöchigen Modell werden Überstunden über den Zeitraum gezählt: Der Wochenstundenzettel und die nach Satz eingegebenen Stunden werden nicht berücksichtigt.",
    "Bij een regeling over meerdere weken worden overuren over de periode geteld: de wekelijkse urenstaat en de per percentage ingevoerde uren tellen niet mee.",
    "Con una modulazione su più settimane, gli straordinari si conteggiano sul periodo: il prospetto settimanale e le ore inserite per tasso non sono considerati.",
    "Con una distribución en varias semanas, las horas extraordinarias se computan sobre el periodo: el registro semanal y las horas introducidas por porcentaje no se tienen en cuenta.",
  ],
  'al.amen_en_cours.titre': ["Période de référence en cours", "Reference period in progress", "Bezugszeitraum läuft", "Referteperiode loopt", "Periodo di riferimento in corso", "Periodo de referencia en curso"],
  'al.amen_en_cours.texte': [
    "Les heures au-delà de la moyenne de 35 h (ou de la limite annuelle) se décomptent à l'issue de la période : rien n'est payé à ce titre ce mois-ci. Seules les heures au-delà d'une limite hebdomadaire de l'accord le sont.",
    "Hours above the 35-hour average (or the annual limit) are counted at the end of the period: nothing is paid for them this month. Only hours above a weekly limit set by the agreement are.",
    "Stunden über dem Durchschnitt von 35 Std. (oder der Jahresgrenze) werden am Ende des Zeitraums gezählt: Dafür wird diesen Monat nichts bezahlt. Nur Stunden über einer wöchentlichen Grenze der Vereinbarung.",
    "Uren boven het gemiddelde van 35 u (of de jaargrens) worden aan het einde van de periode geteld: daarvoor wordt deze maand niets betaald. Alleen uren boven een weekgrens van het akkoord wel.",
    "Le ore oltre la media di 35 h (o il limite annuale) si conteggiano alla fine del periodo: questo mese non si paga nulla a tale titolo. Solo le ore oltre un limite settimanale dell'accordo.",
    "Las horas por encima de la media de 35 h (o del límite anual) se computan al final del periodo: este mes no se paga nada por ellas. Solo las horas por encima de un límite semanal del convenio.",
  ],
  'al.amen_maj.titre': ["Majoration des heures de fin de période", "Premium for end-of-period hours", "Zuschlag für Stunden am Ende des Zeitraums", "Toeslag voor uren aan het einde van de periode", "Maggiorazione delle ore di fine periodo", "Recargo de las horas de fin de periodo"],
  'al.amen_maj.texte': [
    "Les textes ne répartissent pas les heures de fin de période entre +25 % et +50 %. Le simulateur applique +25 % aux 8 premières heures par semaine de la période, +50 % au-delà (ici {h25} h à +25 %, {h50} h à +50 %), par analogie avec le décompte hebdomadaire. Un accord peut fixer d'autres taux.",
    "The texts do not split end-of-period hours between +25% and +50%. The simulator applies +25% to the first 8 hours per week of the period, +50% beyond (here {h25} h at +25%, {h50} h at +50%), by analogy with the weekly count. An agreement may set other rates.",
    "Die Texte teilen die Stunden am Ende des Zeitraums nicht zwischen +25 % und +50 % auf. Der Simulator wendet +25 % auf die ersten 8 Stunden je Woche des Zeitraums an, +50 % darüber (hier {h25} Std. zu +25 %, {h50} Std. zu +50 %), in Anlehnung an die wöchentliche Zählung. Eine Vereinbarung kann andere Sätze festlegen.",
    "De teksten verdelen de uren aan het einde van de periode niet tussen +25 % en +50 %. De simulator past +25 % toe op de eerste 8 uur per week van de periode, +50 % daarboven (hier {h25} u tegen +25 %, {h50} u tegen +50 %), naar analogie met de wekelijkse telling. Een akkoord kan andere percentages vastleggen.",
    "I testi non ripartiscono le ore di fine periodo tra +25 % e +50 %. Il simulatore applica +25 % alle prime 8 ore per settimana del periodo, +50 % oltre (qui {h25} h al +25 %, {h50} h al +50 %), per analogia con il conteggio settimanale. Un accordo può fissare altri tassi.",
    "Los textos no reparten las horas de fin de periodo entre +25 % y +50 %. El simulador aplica +25 % a las 8 primeras horas por semana del periodo, +50 % más allá (aquí {h25} h al +25 %, {h50} h al +50 %), por analogía con el cómputo semanal. Un convenio puede fijar otros porcentajes.",
  ],
  'al.amen_lim_hebdo.titre': ["Limite hebdomadaire sans effet", "Weekly limit has no effect", "Wöchentliche Grenze ohne Wirkung", "Weekgrens zonder effect", "Limite settimanale senza effetto", "Límite semanal sin efecto"],
  'al.amen_lim_hebdo.texte': [
    "La limite hebdomadaire de l'accord doit dépasser 35 h ; {limite} h est ignorée.",
    "The agreement's weekly limit must exceed 35 h; {limite} h is ignored.",
    "Die wöchentliche Grenze der Vereinbarung muss über 35 Std. liegen; {limite} Std. wird ignoriert.",
    "De weekgrens van het akkoord moet boven 35 u liggen; {limite} u wordt genegeerd.",
    "Il limite settimanale dell'accordo deve superare 35 h; {limite} h è ignorato.",
    "El límite semanal del convenio debe superar 35 h; {limite} h se ignora.",
  ],
  'al.amen_lim_an.titre': ["Limite annuelle au-delà de 1 607 h", "Annual limit above 1,607 h", "Jahresgrenze über 1.607 Std.", "Jaargrens boven 1.607 u", "Limite annuale oltre 1.607 h", "Límite anual superior a 1.607 h"],
  'al.amen_lim_an.texte': [
    "L'accord peut seulement abaisser le seuil de 1 607 h ; {limite} h ne peut pas s'appliquer.",
    "The agreement can only lower the 1,607-hour threshold; {limite} h cannot apply.",
    "Die Vereinbarung kann die Schwelle von 1.607 Std. nur senken; {limite} Std. kann nicht gelten.",
    "Het akkoord kan de drempel van 1.607 u alleen verlagen; {limite} u kan niet gelden.",
    "L'accordo può solo abbassare la soglia di 1.607 h; {limite} h non può applicarsi.",
    "El convenio solo puede reducir el umbral de 1.607 h; {limite} h no puede aplicarse.",
  ],
  'al.amen_periode.titre': ["Période plus longue que le régime sans accord", "Period longer than the no-agreement regime", "Zeitraum länger als ohne Vereinbarung zulässig", "Periode langer dan de regeling zonder akkoord", "Periodo più lungo del regime senza accordo", "Periodo más largo que el régimen sin convenio"],
  'al.amen_periode.texte': [
    "Sans accord collectif, l'employeur ne peut aménager le temps de travail que sur {max} semaines au plus. Une période de {semaines} semaines suppose un accord (un an au plus, trois si la branche l'autorise).",
    "Without a collective agreement, the employer may arrange working time over {max} weeks at most. A {semaines}-week period requires an agreement (one year at most, three if the branch allows it).",
    "Ohne Kollektivvereinbarung darf der Arbeitgeber die Arbeitszeit höchstens über {max} Wochen verteilen. Ein Zeitraum von {semaines} Wochen setzt eine Vereinbarung voraus (höchstens ein Jahr, drei, wenn die Branche es erlaubt).",
    "Zonder collectief akkoord mag de werkgever de arbeidstijd over hoogstens {max} weken spreiden. Een periode van {semaines} weken vereist een akkoord (hoogstens een jaar, drie als de sector het toestaat).",
    "Senza accordo collettivo, il datore di lavoro può modulare l'orario solo su {max} settimane al massimo. Un periodo di {semaines} settimane richiede un accordo (un anno al massimo, tre se il settore lo consente).",
    "Sin convenio colectivo, el empleador solo puede distribuir la jornada en {max} semanas como máximo. Un periodo de {semaines} semanas requiere un convenio (un año como máximo, tres si el sector lo autoriza).",
  ],
  'al.sol_date.titre': ["Journée de solidarité sans date", "Solidarity day without a date", "Solidaritätstag ohne Datum", "Solidariteitsdag zonder datum", "Giornata di solidarietà senza data", "Jornada de solidaridad sin fecha"],
  'al.sol_date.texte': [
    "Saisissez la date de la journée de solidarité : rien n'est appliqué sans elle.",
    "Enter the date of the solidarity day: nothing is applied without it.",
    "Geben Sie das Datum des Solidaritätstags ein: ohne Datum wird nichts angewendet.",
    "Vul de datum van de solidariteitsdag in: zonder datum wordt niets toegepast.",
    "Inserite la data della giornata di solidarietà: senza di essa non si applica nulla.",
    "Introduzca la fecha de la jornada de solidaridad: sin ella no se aplica nada.",
  ],
  'al.sol_mai.titre': ["Le 1er mai ne peut pas être la journée de solidarité", "1 May cannot be the solidarity day", "Der 1. Mai kann nicht der Solidaritätstag sein", "1 mei kan niet de solidariteitsdag zijn", "Il 1° maggio non può essere la giornata di solidarietà", "El 1 de mayo no puede ser la jornada de solidaridad"],
  'al.sol_mai.texte': [
    "Un jour férié précédemment chômé peut être retenu, sauf le 1er mai : rien n'est retiré, l'indemnité du 1er mai travaillé reste due.",
    "A previously non-working public holiday may be chosen, except 1 May: nothing is deducted, the 1 May worked allowance remains due.",
    "Ein bisher arbeitsfreier Feiertag kann gewählt werden, außer dem 1. Mai: nichts wird abgezogen, die Vergütung für den gearbeiteten 1. Mai bleibt geschuldet.",
    "Een voorheen niet-gewerkte feestdag mag worden gekozen, behalve 1 mei: er wordt niets afgetrokken, de vergoeding voor gewerkte 1 mei blijft verschuldigd.",
    "Può essere scelto un giorno festivo prima non lavorato, tranne il 1° maggio: nulla è detratto, l'indennità del 1° maggio lavorato resta dovuta.",
    "Puede elegirse un festivo antes no trabajado, salvo el 1 de mayo: no se descuenta nada, la indemnización del 1 de mayo trabajado sigue debiéndose.",
  ],
  'al.sol_forfait.titre': ["Journée de solidarité en forfait jours", "Solidarity day on a day-based package", "Solidaritätstag bei Tagespauschale", "Solidariteitsdag bij dagenforfait", "Giornata di solidarietà a forfait giornaliero", "Jornada de solidaridad en forfait en días"],
  'al.sol_forfait.texte': [
    "En forfait jours, la journée de solidarité ne donne pas lieu à rémunération dans la limite de la valeur d'une journée : le salaire mensuel ne bouge pas.",
    "On a day-based package, the solidarity day is unpaid up to the value of one day: monthly pay does not change.",
    "Bei Tagespauschale wird der Solidaritätstag bis zum Wert eines Tages nicht vergütet: das Monatsgehalt ändert sich nicht.",
    "Bij een dagenforfait wordt de solidariteitsdag niet betaald tot de waarde van één dag: het maandloon verandert niet.",
    "A forfait giornaliero, la giornata di solidarietà non è retribuita nel limite del valore di una giornata: la retribuzione mensile non cambia.",
    "En forfait en días, la jornada de solidaridad no se remunera hasta el valor de un día: el salario mensual no cambia.",
  ],
  'al.sol_deja.titre': ["Journée de solidarité déjà accomplie cette année", "Solidarity day already worked this year", "Solidaritätstag in diesem Jahr bereits geleistet", "Solidariteitsdag dit jaar al gewerkt", "Giornata di solidarietà già svolta quest'anno", "Jornada de solidaridad ya realizada este año"],
  'al.sol_deja.texte': [
    "Le salarié a déjà accompli la journée de solidarité chez un autre employeur : les heures de ce jour sont rémunérées en plus, s'imputent sur le contingent d'heures supplémentaires ou sur les heures complémentaires et ouvrent une contrepartie en repos. Il peut refuser sans faute. Rien n'est retiré : saisissez ces heures dans le relevé pour qu'elles soient payées.",
    "The employee already worked the solidarity day for another employer: the hours of this day are paid in addition, count against the overtime quota or the additional hours, and give rise to compensatory rest. The employee may refuse without fault. Nothing is deducted: enter these hours in the timesheet so that they are paid.",
    "Der Arbeitnehmer hat den Solidaritätstag bereits bei einem anderen Arbeitgeber geleistet: die Stunden dieses Tages werden zusätzlich vergütet, auf das Überstundenkontingent oder die Mehrstunden angerechnet und begründen einen Freizeitausgleich. Er kann ohne Verschulden ablehnen. Nichts wird abgezogen: tragen Sie diese Stunden in den Stundenzettel ein, damit sie bezahlt werden.",
    "De werknemer heeft de solidariteitsdag al bij een andere werkgever gewerkt: de uren van deze dag worden extra betaald, tellen mee voor het overurencontingent of de aanvullende uren en geven recht op compenserende rust. Hij mag zonder fout weigeren. Er wordt niets afgetrokken: vul deze uren in de urenstaat in zodat ze betaald worden.",
    "Il dipendente ha già svolto la giornata di solidarietà presso un altro datore di lavoro: le ore di questo giorno sono retribuite in più, si imputano sul contingente di straordinari o sulle ore supplementari e danno diritto a un riposo compensativo. Può rifiutare senza colpa. Nulla è detratto: inserite queste ore nel prospetto perché siano pagate.",
    "El trabajador ya realizó la jornada de solidaridad con otro empleador: las horas de este día se remuneran aparte, se imputan al contingente de horas extraordinarias o a las horas complementarias y dan derecho a descanso compensatorio. Puede negarse sin falta. No se descuenta nada: introduzca estas horas en el registro para que se paguen.",
  ],
  'al.sol_releve.titre': ["Journée de solidarité retirée du relevé", "Solidarity day removed from the timesheet", "Solidaritätstag aus dem Stundenzettel entfernt", "Solidariteitsdag uit de urenstaat gehaald", "Giornata di solidarietà tolta dal prospetto ore", "Jornada de solidaridad retirada del registro"],
  'al.sol_releve.texte': [
    "{heures} h retirées de la semaine {semaine} du relevé : elles ne sont pas payées, ne comptent ni en heures supplémentaires ou complémentaires ni sur le contingent, et n'ouvrent pas de repos compensateur (limite : {limite} h).",
    "{heures} h removed from week {semaine} of the timesheet: they are not paid, count neither as overtime or additional hours nor against the quota, and give no compensatory rest (limit: {limite} h).",
    "{heures} h aus Woche {semaine} des Stundenzettels entfernt: sie werden nicht bezahlt, zählen weder als Über- oder Mehrstunden noch auf das Kontingent und begründen keinen Freizeitausgleich (Grenze: {limite} h).",
    "{heures} u uit week {semaine} van de urenstaat gehaald: ze worden niet betaald, tellen niet als over- of aanvullende uren noch voor het contingent en geven geen compenserende rust (grens: {limite} u).",
    "{heures} h tolte dalla settimana {semaine} del prospetto: non sono pagate, non contano come straordinari o ore supplementari né sul contingente e non danno riposo compensativo (limite: {limite} h).",
    "{heures} h retiradas de la semana {semaine} del registro: no se pagan, no cuentan como horas extraordinarias o complementarias ni en el contingente y no dan descanso compensatorio (límite: {limite} h).",
  ],
  'al.sol_amen.titre': ["Journée de solidarité retirée de la période", "Solidarity day removed from the period", "Solidaritätstag aus dem Zeitraum entfernt", "Solidariteitsdag uit de periode gehaald", "Giornata di solidarietà tolta dal periodo", "Jornada de solidaridad retirada del periodo"],
  'al.sol_amen.texte': [
    "{heures} h retirées de la semaine {semaine} du mois dans l'aménagement : elles ne sont pas payées et ne comptent pas en heures supplémentaires.",
    "{heures} h removed from week {semaine} of the month in the working-time arrangement: they are not paid and do not count as overtime.",
    "{heures} h aus Woche {semaine} des Monats in der Arbeitszeitregelung entfernt: sie werden nicht bezahlt und zählen nicht als Überstunden.",
    "{heures} u uit week {semaine} van de maand in de arbeidstijdregeling gehaald: ze worden niet betaald en tellen niet als overuren.",
    "{heures} h tolte dalla settimana {semaine} del mese nella modulazione dell'orario: non sono pagate e non contano come straordinari.",
    "{heures} h retiradas de la semana {semaine} del mes en la ordenación del tiempo de trabajo: no se pagan y no cuentan como horas extraordinarias.",
  ],
  'al.sol_sans_releve.titre': ["Journée de solidarité sans relevé", "Solidarity day without a timesheet", "Solidaritätstag ohne Stundenzettel", "Solidariteitsdag zonder urenstaat", "Giornata di solidarietà senza prospetto ore", "Jornada de solidaridad sin registro"],
  'al.sol_sans_releve.texte': [
    "Sans relevé d'heures, le salaire mensuel ne bouge pas : les {heures} h ne sont pas payées. Des heures supplémentaires ou complémentaires saisies par taux ne doivent pas les inclure.",
    "Without a timesheet, monthly pay does not change: the {heures} h are not paid. Overtime or additional hours entered by rate must not include them.",
    "Ohne Stundenzettel ändert sich das Monatsgehalt nicht: die {heures} h werden nicht bezahlt. Nach Satz eingegebene Über- oder Mehrstunden dürfen sie nicht enthalten.",
    "Zonder urenstaat verandert het maandloon niet: de {heures} u worden niet betaald. Per tarief ingevoerde over- of aanvullende uren mogen ze niet bevatten.",
    "Senza prospetto ore la retribuzione mensile non cambia: le {heures} h non sono pagate. Gli straordinari o le ore supplementari inseriti per aliquota non devono includerle.",
    "Sin registro de horas el salario mensual no cambia: las {heures} h no se pagan. Las horas extraordinarias o complementarias introducidas por tipo no deben incluirlas.",
  ],
  'al.sol_semaine.titre': ["Semaine de la journée de solidarité introuvable", "Week of the solidarity day not found", "Woche des Solidaritätstags nicht gefunden", "Week van de solidariteitsdag niet gevonden", "Settimana della giornata di solidarietà non trovata", "Semana de la jornada de solidaridad no encontrada"],
  'al.sol_semaine.texte': [
    "Le jour ne tombe dans aucune semaine saisie (semaine 1 = celle qui contient le 1er du mois de paie) : indiquez la semaine. Rien n'est retiré.",
    "The day falls in no entered week (week 1 = the one containing the 1st of the pay month): state the week. Nothing is deducted.",
    "Der Tag fällt in keine eingegebene Woche (Woche 1 = die Woche mit dem 1. des Abrechnungsmonats): geben Sie die Woche an. Nichts wird abgezogen.",
    "De dag valt in geen ingevoerde week (week 1 = de week met de 1e van de betaalmaand): geef de week op. Er wordt niets afgetrokken.",
    "Il giorno non cade in nessuna settimana inserita (settimana 1 = quella che contiene il 1° del mese di paga): indicate la settimana. Nulla è detratto.",
    "El día no cae en ninguna semana introducida (semana 1 = la que contiene el día 1 del mes de pago): indique la semana. No se descuenta nada.",
  ],
  'al.sol_ferie.titre': ["Férié travaillé le jour de solidarité", "Public holiday worked on the solidarity day", "Gearbeiteter Feiertag am Solidaritätstag", "Gewerkte feestdag op de solidariteitsdag", "Festivo lavorato nella giornata di solidarietà", "Festivo trabajado en la jornada de solidaridad"],
  'al.sol_ferie.texte': [
    "{heures} h du férié travaillé ne sont pas majorées : ce sont les heures de la journée de solidarité, qui ne donnent pas lieu à rémunération. Le texte ne vise pas la majoration en propre : c'est la lecture retenue par le simulateur.",
    "{heures} h of the worked public holiday are not paid at a premium: they are the hours of the solidarity day, which are unpaid. The text does not mention the premium as such: this is the simulator's reading.",
    "{heures} h des gearbeiteten Feiertags werden nicht mit Zuschlag bezahlt: es sind die Stunden des Solidaritätstags, die nicht vergütet werden. Der Text erwähnt den Zuschlag nicht ausdrücklich: das ist die Lesart des Simulators.",
    "{heures} u van de gewerkte feestdag krijgen geen toeslag: het zijn de uren van de solidariteitsdag, die niet betaald worden. De tekst noemt de toeslag niet als zodanig: dit is de lezing van de simulator.",
    "{heures} h del festivo lavorato non sono maggiorate: sono le ore della giornata di solidarietà, che non sono retribuite. Il testo non menziona la maggiorazione in quanto tale: è la lettura del simulatore.",
    "{heures} h del festivo trabajado no llevan recargo: son las horas de la jornada de solidaridad, que no se remuneran. El texto no menciona el recargo como tal: es la lectura del simulador.",
  ],
  'al.sol_au_dela.titre': ["Heures au-delà de la journée de solidarité", "Hours beyond the solidarity day", "Stunden über den Solidaritätstag hinaus", "Uren boven de solidariteitsdag", "Ore oltre la giornata di solidarietà", "Horas más allá de la jornada de solidaridad"],
  'al.sol_au_dela.texte': [
    "Au-delà de {limite} h, les {heures} h restantes de ce jour sont payées comme toute heure de la semaine.",
    "Beyond {limite} h, the remaining {heures} h of this day are paid like any hour of the week.",
    "Über {limite} h hinaus werden die übrigen {heures} h dieses Tages wie jede Stunde der Woche bezahlt.",
    "Boven {limite} u worden de resterende {heures} u van deze dag betaald als elk uur van de week.",
    "Oltre {limite} h, le restanti {heures} h di questo giorno sono pagate come ogni ora della settimana.",
    "Más allá de {limite} h, las {heures} h restantes de este día se pagan como cualquier hora de la semana.",
  ],
  'al.mut_dispense.titre': ["Dispense d'adhésion à la complémentaire santé", "Exemption from the company health plan", "Befreiung von der betrieblichen Zusatzkrankenversicherung", "Vrijstelling van de collectieve ziektekostenverzekering", "Esenzione dall'assicurazione sanitaria aziendale", "Dispensa de adhesión al seguro médico de empresa"],
  'al.mut_dispense.texte': [
    "Aucune cotisation de complémentaire santé. Le salarié peut demander une dispense notamment s'il est déjà couvert par un autre contrat collectif obligatoire (y compris comme ayant droit), par un contrat individuel jusqu'à son échéance, par la complémentaire santé solidaire, s'il est en CDD ou en mission courte ou à temps partiel de 15 h au plus par semaine (versement santé possible), ou s'il était présent à la mise en place du régime par décision unilatérale avec cotisation salariale (demande écrite). D'autres cas (CDD, apprentis) supposent que l'acte fondateur le prévoie. La plupart de ces dispenses ne valent que pour la santé : la prévoyance reste due. Le versement santé n'est pas calculé.",
    "No health plan contribution. The employee may request an exemption in particular if already covered by another mandatory group contract (including as a dependant), by an individual contract until it expires, by the complémentaire santé solidaire, if on a short fixed-term contract or assignment or part-time of 15 hours a week or less (health payment possible), or if present when the plan was set up by unilateral employer decision with an employee contribution (written request). Other cases (fixed-term contracts, apprentices) require the founding act to allow it. Most of these exemptions cover health only: provident cover remains due. The health payment is not calculated.",
    "Kein Beitrag zur Zusatzkrankenversicherung. Der Arbeitnehmer kann eine Befreiung insbesondere beantragen, wenn er bereits durch einen anderen verpflichtenden Kollektivvertrag (auch als Mitversicherter), durch einen Einzelvertrag bis zu dessen Ablauf oder durch die complémentaire santé solidaire versichert ist, bei kurzer Befristung oder Leiharbeit oder Teilzeit von höchstens 15 Stunden pro Woche (Gesundheitszahlung möglich) oder wenn er bei Einführung des Systems durch einseitige Entscheidung mit Arbeitnehmerbeitrag bereits beschäftigt war (schriftlicher Antrag). Andere Fälle (Befristung, Auszubildende) setzen voraus, dass der Gründungsakt sie vorsieht. Die meisten Befreiungen gelten nur für die Gesundheit: die Vorsorge bleibt geschuldet. Die Gesundheitszahlung wird nicht berechnet.",
    "Geen bijdrage aanvullende ziektekostenverzekering. De werknemer kan vrijstelling vragen met name als hij al gedekt is door een ander verplicht collectief contract (ook als medeverzekerde), door een individueel contract tot de vervaldatum, door de complémentaire santé solidaire, bij een korte tijdelijke of uitzendopdracht of deeltijd van ten hoogste 15 uur per week (gezondheidsvergoeding mogelijk), of als hij in dienst was toen de regeling bij eenzijdige beslissing met werknemersbijdrage werd ingevoerd (schriftelijk verzoek). Andere gevallen (tijdelijke contracten, leerlingen) vereisen dat de oprichtingsakte ze toestaat. De meeste vrijstellingen gelden alleen voor gezondheid: de voorzorg blijft verschuldigd. De gezondheidsvergoeding wordt niet berekend.",
    "Nessun contributo all'assicurazione sanitaria integrativa. Il dipendente può chiedere l'esenzione in particolare se già coperto da un altro contratto collettivo obbligatorio (anche come avente diritto), da un contratto individuale fino alla scadenza, dalla complémentaire santé solidaire, se a tempo determinato o in missione breve o a tempo parziale di 15 ore settimanali al massimo (versamento sanitario possibile), o se presente all'istituzione del regime per decisione unilaterale con contributo del dipendente (domanda scritta). Altri casi (tempo determinato, apprendisti) richiedono che l'atto istitutivo lo preveda. La maggior parte delle esenzioni vale solo per la sanità: la previdenza resta dovuta. Il versamento sanitario non è calcolato.",
    "Ninguna cotización al seguro médico complementario. El trabajador puede pedir la dispensa en particular si ya está cubierto por otro contrato colectivo obligatorio (incluso como beneficiario), por un contrato individual hasta su vencimiento, por la complémentaire santé solidaire, si tiene un contrato temporal o misión corta o tiempo parcial de 15 horas semanales como máximo (pago sanitario posible), o si estaba presente al implantarse el régimen por decisión unilateral con cotización del trabajador (solicitud escrita). Otros casos (temporales, aprendices) exigen que el acto fundador lo prevea. La mayoría de estas dispensas solo valen para la salud: la previsión sigue debiéndose. El pago sanitario no se calcula.",
  ],
  'al.ccn.titre': ['Minimum conventionnel (IDCC 0016)', 'Collective-agreement minimum (IDCC 0016)', 'Tarifliches Minimum (IDCC 0016)', 'Sectoraal minimum (IDCC 0016)', 'Minimo contrattuale (IDCC 0016)', 'Mínimo de convenio (IDCC 0016)'],
  'al.ccn.texte': [
    "Le salaire de base doit atteindre le taux de votre coefficient, majoré de l'ancienneté, et jamais moins que le SMIC. Choisissez le classement dans Paramètres pour un contrôle automatique.",
    'Base salary must reach the rate for your grade, increased for seniority, and never less than the minimum wage. Choose the grade in Settings for an automatic check.',
    'Das Grundgehalt muss den Satz Ihrer Einstufung samt Betriebszugehörigkeitszuschlag erreichen und nie unter dem Mindestlohn liegen. Wählen Sie die Einstufung in den Einstellungen für eine automatische Prüfung.',
    'Het basisloon moet het tarief van uw coëfficiënt halen, verhoogd met de anciënniteit, en nooit lager dan het minimumloon. Kies de indeling in Instellingen voor een automatische toetsing.',
    'La retribuzione base deve raggiungere l’importo del vostro livello, maggiorato dell’anzianità, e mai meno del salario minimo. Scegliete l’inquadramento nelle Impostazioni per una verifica automatica.',
    'El salario base debe alcanzar el importe de su coeficiente, incrementado por antigüedad, y nunca menos que el salario mínimo. Elija la clasificación en Ajustes para una comprobación automática.',
  ],
  'al.ccn_bas.titre': ['Salaire de base inférieur au minimum conventionnel', 'Base salary below the collective-agreement minimum', 'Grundgehalt unter dem tariflichen Minimum', 'Basisloon onder het sectorale minimum', 'Retribuzione base inferiore al minimo contrattuale', 'Salario base inferior al mínimo de convenio'],
  'al.ccn_bas.texte': [
    "Coefficient {coef} : minimum conventionnel de {taux_h} € de l'heure, soit {minimum} € bruts par mois pour ce temps de travail (palier d'ancienneté : {palier} an(s)). Le salaire de base ({base} €) est inférieur de {ecart} €.",
    'Grade {coef}: agreement minimum of €{taux_h} per hour, i.e. €{minimum} gross a month for this working time (seniority step: {palier} year(s)). Base salary (€{base}) falls short by €{ecart}.',
    'Koeffizient {coef}: tarifliches Minimum von {taux_h} € pro Stunde, also {minimum} € brutto im Monat für diese Arbeitszeit (Stufe der Betriebszugehörigkeit: {palier} Jahr(e)). Das Grundgehalt ({base} €) liegt {ecart} € darunter.',
    'Coëfficiënt {coef}: sectoraal minimum van {taux_h} € per uur, of {minimum} € bruto per maand voor deze arbeidsduur (anciënniteitstrap: {palier} jaar). Het basisloon ({base} €) ligt {ecart} € lager.',
    'Coefficiente {coef}: minimo contrattuale di {taux_h} € l’ora, cioè {minimum} € lordi al mese per questo orario (scatto di anzianità: {palier} anno/i). La retribuzione base ({base} €) è inferiore di {ecart} €.',
    'Coeficiente {coef}: mínimo de convenio de {taux_h} € por hora, es decir {minimum} € brutos al mes para esta jornada (tramo de antigüedad: {palier} año(s)). El salario base ({base} €) queda {ecart} € por debajo.',
  ],
  'al.ccn_ok.titre': ['Minimum conventionnel respecté', 'Collective-agreement minimum met', 'Tarifliches Minimum eingehalten', 'Sectoraal minimum gehaald', 'Minimo contrattuale rispettato', 'Mínimo de convenio respetado'],
  'al.ccn_ok.texte': [
    "Coefficient {coef} : minimum conventionnel de {taux_h} € de l'heure, soit {minimum} € bruts par mois pour ce temps de travail (palier d'ancienneté : {palier} an(s)). Le salaire de base ({base} €) le respecte. La garantie annuelle de rémunération, elle, se vérifie sur l'année civile.",
    'Grade {coef}: agreement minimum of €{taux_h} per hour, i.e. €{minimum} gross a month for this working time (seniority step: {palier} year(s)). Base salary (€{base}) meets it. The guaranteed annual pay is checked over the calendar year.',
    'Koeffizient {coef}: tarifliches Minimum von {taux_h} € pro Stunde, also {minimum} € brutto im Monat für diese Arbeitszeit (Stufe der Betriebszugehörigkeit: {palier} Jahr(e)). Das Grundgehalt ({base} €) hält es ein. Die garantierte Jahresvergütung wird über das Kalenderjahr geprüft.',
    'Coëfficiënt {coef}: sectoraal minimum van {taux_h} € per uur, of {minimum} € bruto per maand voor deze arbeidsduur (anciënniteitstrap: {palier} jaar). Het basisloon ({base} €) haalt het. De gegarandeerde jaarbeloning wordt over het kalenderjaar getoetst.',
    'Coefficiente {coef}: minimo contrattuale di {taux_h} € l’ora, cioè {minimum} € lordi al mese per questo orario (scatto di anzianità: {palier} anno/i). La retribuzione base ({base} €) lo rispetta. La garanzia annua di retribuzione si verifica sull’anno solare.',
    'Coeficiente {coef}: mínimo de convenio de {taux_h} € por hora, es decir {minimum} € brutos al mes para esta jornada (tramo de antigüedad: {palier} año(s)). El salario base ({base} €) lo respeta. La garantía anual de remuneración se comprueba sobre el año natural.',
  ],
  'al.ccn_smic.titre': ['Minimum conventionnel rattrapé par le SMIC', 'Agreement minimum overtaken by the minimum wage', 'Tarifliches Minimum vom Mindestlohn überholt', 'Sectoraal minimum ingehaald door het minimumloon', 'Minimo contrattuale superato dal salario minimo', 'Mínimo de convenio superado por el salario mínimo'],
  'al.ccn_smic.texte': [
    "Coefficient {coef} : le minimum conventionnel ({minimum} € pour ce temps de travail) est inférieur au SMIC ({smic} €). C'est le SMIC qui s'applique : la grille de la branche n'a pas suivi la revalorisation du salaire minimum.",
    'Grade {coef}: the agreement minimum (€{minimum} for this working time) is below the minimum wage (€{smic}). The minimum wage applies: the sector scale has not kept up with its increases.',
    'Koeffizient {coef}: das tarifliche Minimum ({minimum} € für diese Arbeitszeit) liegt unter dem Mindestlohn ({smic} €). Es gilt der Mindestlohn: die Branchentabelle ist seinen Erhöhungen nicht gefolgt.',
    'Coëfficiënt {coef}: het sectorale minimum ({minimum} € voor deze arbeidsduur) ligt onder het minimumloon ({smic} €). Het minimumloon geldt: de sectorschaal heeft de verhogingen niet gevolgd.',
    'Coefficiente {coef}: il minimo contrattuale ({minimum} € per questo orario) è inferiore al salario minimo ({smic} €). Si applica il salario minimo: la tabella di settore non ne ha seguito gli aumenti.',
    'Coeficiente {coef}: el mínimo de convenio ({minimum} € para esta jornada) es inferior al salario mínimo ({smic} €). Se aplica el salario mínimo: la tabla del sector no ha seguido sus subidas.',
  ],
  'al.ccn_inconnu.titre': ['Minimum conventionnel non contrôlé', 'Agreement minimum not checked', 'Tarifliches Minimum nicht geprüft', 'Sectoraal minimum niet getoetst', 'Minimo contrattuale non verificato', 'Mínimo de convenio no comprobado'],
  'al.ccn_inconnu.texte': [
    "Aucune grille en base pour le coefficient {coef} à la date de paie (les grilles recopiées ne remontent qu'à leur dernier avenant) : pas de contrôle.",
    'No scale on record for grade {coef} at the pay date (the copied scales only go back to their latest amendment): no check.',
    'Keine Tabelle für Koeffizient {coef} zum Abrechnungsdatum (die übernommenen Tabellen reichen nur bis zu ihrer letzten Änderung zurück): keine Prüfung.',
    'Geen schaal voor coëfficiënt {coef} op de loondatum (de overgenomen schalen gaan maar terug tot hun laatste wijziging): geen toetsing.',
    'Nessuna tabella per il coefficiente {coef} alla data di paga (le tabelle riprese risalgono solo all’ultimo accordo): nessuna verifica.',
    'Ninguna tabla para el coeficiente {coef} en la fecha de pago (las tablas copiadas solo remontan a su última modificación): sin comprobación.',
  ],
  'al.sans_montant.titre': ['Cotisations sans montant à ce salaire', 'Contributions with no amount at this pay', 'Beiträge ohne Betrag bei diesem Lohn', 'Bijdragen zonder bedrag bij dit loon', 'Contributi senza importo a questa retribuzione', 'Cotizaciones sin importe con este salario'],
  'al.sans_montant.texte': [
    "Ces lignes ont un taux mais leur assiette est nulle à ce salaire (seuil d'affiliation, plancher ou exonération ; l'explication de chaque ligne en donne la règle) : {lignes}.",
    'These lines have a rate but their base is zero at this pay (coverage threshold, floor or exemption; each line’s explanation gives the rule): {lignes}.',
    'Diese Zeilen haben einen Satz, aber ihre Bemessungsgrundlage ist bei diesem Lohn null (Versicherungsschwelle, Untergrenze oder Befreiung; die Erläuterung jeder Zeile nennt die Regel): {lignes}.',
    'Deze lijnen hebben een tarief, maar hun grondslag is nul bij dit loon (aansluitingsdrempel, ondergrens of vrijstelling; de toelichting van elke lijn geeft de regel): {lignes}.',
    'Queste righe hanno un’aliquota ma la loro base è nulla a questa retribuzione (soglia di iscrizione, minimo o esenzione; la spiegazione di ogni riga ne indica la regola): {lignes}.',
    'Estas líneas tienen un tipo, pero su base es nula con este salario (umbral de afiliación, mínimo o exención; la explicación de cada línea indica la regla): {lignes}.',
  ],
  'al.ccn.lien': ['Voir la grille dans le Chakrram ›', 'See the scale in the Chakrram ›', 'Tabelle im Chakrram ansehen ›', 'Bekijk de schaal in het Chakrram ›', 'Vedi la tabella nel Chakrram ›', 'Ver la tabla en el Chakrram ›'],

  // ── Conversion du montant saisi au changement de pays (main.js, _majDeviseSaisie)
  'cv.note': [
    '≈ {montant} {devise} convertis · cours BCE du {date}',
    '≈ {montant} {devise} converted · ECB rate of {date}',
    '≈ {montant} {devise} umgerechnet · EZB-Kurs vom {date}',
    '≈ {montant} {devise} omgerekend · ECB-koers van {date}',
    '≈ {montant} {devise} convertiti · tasso BCE del {date}',
    '≈ {montant} {devise} convertidos · tipo del BCE del {date}',
  ],
  'cv.indispo': [
    'Cours de change indisponible : montant laissé tel quel, à saisir en {devise}.',
    'Exchange rate unavailable: amount left as is, enter it in {devise}.',
    'Wechselkurs nicht verfügbar: Betrag unverändert, bitte in {devise} eingeben.',
    'Wisselkoers niet beschikbaar: bedrag ongewijzigd, vul het in {devise} in.',
    'Tasso di cambio non disponibile: importo lasciato invariato, da inserire in {devise}.',
    'Tipo de cambio no disponible: importe sin cambios, introdúzcalo en {devise}.',
  ],
  'cv.manque': [
    'Pas de cours pour {manque} : montant laissé tel quel, à saisir en {devise}.',
    'No rate for {manque}: amount left as is, enter it in {devise}.',
    'Kein Kurs für {manque}: Betrag unverändert, bitte in {devise} eingeben.',
    'Geen koers voor {manque}: bedrag ongewijzigd, vul het in {devise} in.',
    'Nessun tasso per {manque}: importo lasciato invariato, da inserire in {devise}.',
    'Sin tipo de cambio para {manque}: importe sin cambios, introdúzcalo en {devise}.',
  ],
};

/**
 * Phrase `cle` dans la langue `lang`, paramètres {nom} substitués. Repli sur
 * le français si la langue ou la clé manque ; un paramètre absent reste visible
 * tel quel ({nom}) plutôt que de disparaître en silence.
 */
export function tx(cle, lang, vars = {}) {
  const row = TEXTES[cle];
  if (!row) return cle;
  const gabarit = row[IDX[lang] ?? 0] ?? row[0];
  return gabarit.replace(/\{(\w+)\}/g, (m, k) => (k in vars ? String(vars[k]) : m));
}

// ── « En clair » : ce que finance chaque ligne du bulletin, pour qui la lit
// sans être du métier. Une phrase, sans chiffre (un chiffre se périme ; le
// détail technique et la référence suivent). Clé = code de cotisation du moteur.
export const EN_CLAIR = {
  "titre": [
    "En clair",
    "In plain words",
    "Einfach gesagt",
    "Eenvoudig gezegd",
    "In parole semplici",
    "En pocas palabras"
  ],
  "SS_MALADIE": [
    "Finance l'Assurance maladie : remboursement de vos soins, indemnités journalières en arrêt maladie ou maternité, pension d'invalidité, capital décès. Aujourd'hui payée par l'employeur seul.",
    "Funds health insurance: reimbursement of your care, daily allowances during sick or maternity leave, disability pension, death benefit. Now paid by the employer only.",
    "Finanziert die Krankenversicherung: Erstattung Ihrer Behandlungen, Krankengeld bei Krankheit oder Mutterschaft, Invalidenrente, Sterbegeld. Heute allein vom Arbeitgeber getragen.",
    "Financiert de ziekteverzekering: terugbetaling van uw zorg, uitkeringen bij ziekte of moederschap, invaliditeitspensioen, overlijdenskapitaal. Vandaag enkel ten laste van de werkgever.",
    "Finanzia l’assicurazione malattia: rimborso delle cure, indennità in caso di malattia o maternità, pensione di invalidità, capitale in caso di decesso. Oggi a carico del solo datore.",
    "Financia el seguro de enfermedad: reembolso de su atención médica, prestaciones por enfermedad o maternidad, pensión de invalidez, capital por fallecimiento. Hoy a cargo exclusivo de la empresa."
  ],
  "ALSACE_MOSELLE_MALADIE": [
    "Cotisation du régime local d'Alsace-Moselle, payée par le salarié : elle améliore vos remboursements de soins au-delà du régime général.",
    "Contribution to the local Alsace-Moselle scheme, paid by the employee: it improves your healthcare reimbursements beyond the general scheme.",
    "Beitrag zum lokalen System Elsass-Mosel, vom Arbeitnehmer getragen: Er verbessert Ihre Erstattungen über das allgemeine System hinaus.",
    "Bijdrage aan het lokale stelsel Elzas-Moezel, betaald door de werknemer: ze verbetert uw terugbetalingen bovenop het algemeen stelsel.",
    "Contributo al regime locale di Alsazia-Mosella, a carico del dipendente: migliora i rimborsi delle cure oltre il regime generale.",
    "Cotización al régimen local de Alsacia-Mosela, a cargo del trabajador: mejora los reembolsos de la atención médica más allá del régimen general."
  ],
  "SS_VIEILLESSE_PLAF": [
    "Votre retraite de base de la Sécurité sociale. Elle porte sur le salaire jusqu’au plafond : c’est ce salaire qui entre dans votre compte retraite et servira au calcul de votre pension.",
    "Your social security basic pension. It applies to pay up to the ceiling: that pay is credited to your pension account and will be used to calculate your pension.",
    "Ihre Grundrente der Sozialversicherung. Sie gilt für den Lohn bis zur Bemessungsgrenze: Dieser Lohn wird Ihrem Rentenkonto gutgeschrieben und dient zur Berechnung Ihrer Rente.",
    "Uw basispensioen van de sociale zekerheid. Het geldt voor het loon tot het plafond: dat loon komt op uw pensioenrekening en dient voor de berekening van uw pensioen.",
    "La vostra pensione di base della sicurezza sociale. Riguarda la retribuzione fino al massimale: è questa retribuzione che entra nel conto pensione e servirà al calcolo della pensione.",
    "Su jubilación básica de la seguridad social. Se aplica al salario hasta el tope: ese salario se anota en su cuenta de jubilación y servirá para calcular su pensión."
  ],
  "SS_VIEILLESSE_DEPLAF": [
    "Complément de cotisation à la retraite de base, sur tout le salaire. Elle finance le régime mais, au-delà du plafond, n’augmente pas votre pension.",
    "Additional basic pension contribution on the whole salary. It funds the scheme but, above the ceiling, does not increase your pension.",
    "Zusätzlicher Beitrag zur Grundrente auf den gesamten Lohn. Er finanziert das System, erhöht aber oberhalb der Grenze Ihre Rente nicht.",
    "Aanvullende bijdrage voor het basispensioen op het volledige loon. Ze financiert het stelsel maar verhoogt boven het plafond uw pensioen niet.",
    "Contributo aggiuntivo alla pensione di base su tutta la retribuzione. Finanzia il regime ma, oltre il massimale, non aumenta la pensione.",
    "Cotización adicional a la jubilación básica sobre todo el salario. Financia el régimen pero, por encima del tope, no aumenta su pensión."
  ],
  "FAMILLE": [
    "Finance les allocations familiales et les autres prestations de la CAF. Payée par l’employeur seul ; elle ne dépend pas de votre situation familiale.",
    "Funds family allowances and other family benefits (CAF). Paid by the employer only; it does not depend on your family situation.",
    "Finanziert das Kindergeld und andere Familienleistungen (CAF). Allein vom Arbeitgeber getragen; sie hängt nicht von Ihrer Familiensituation ab.",
    "Financiert de kinderbijslag en andere gezinsuitkeringen (CAF). Enkel ten laste van de werkgever; ze hangt niet af van uw gezinssituatie.",
    "Finanzia gli assegni familiari e le altre prestazioni della CAF. A carico del solo datore; non dipende dalla vostra situazione familiare.",
    "Financia las asignaciones familiares y demás prestaciones de la CAF. A cargo exclusivo de la empresa; no depende de su situación familiar."
  ],
  "AT_MP": [
    "Couvre les accidents du travail, de trajet et les maladies professionnelles : soins pris en charge, indemnités, rente en cas de séquelles. Payée par l’employeur seul, selon les risques de son activité.",
    "Covers work and commuting accidents and occupational diseases: care paid for, allowances, annuity for lasting effects. Paid by the employer only, according to the risks of its activity.",
    "Deckt Arbeits- und Wegeunfälle sowie Berufskrankheiten: übernommene Behandlung, Leistungen, Rente bei Folgeschäden. Allein vom Arbeitgeber getragen, je nach Risiko seiner Tätigkeit.",
    "Dekt arbeids- en wegongevallen en beroepsziekten: zorg ten laste, uitkeringen, rente bij blijvende letsels. Enkel ten laste van de werkgever, volgens de risico’s van zijn activiteit.",
    "Copre infortuni sul lavoro e in itinere e malattie professionali: cure a carico, indennità, rendita in caso di postumi. A carico del solo datore, secondo i rischi dell’attività.",
    "Cubre los accidentes de trabajo y de trayecto y las enfermedades profesionales: atención cubierta, prestaciones, renta en caso de secuelas. A cargo exclusivo de la empresa, según los riesgos de su actividad."
  ],
  "CHOMAGE": [
    "Finance l’assurance chômage : les allocations versées par France Travail si vous perdez votre emploi. Payée par l’employeur seul.",
    "Funds unemployment insurance: the benefits paid by France Travail if you lose your job. Paid by the employer only.",
    "Finanziert die Arbeitslosenversicherung: das von France Travail gezahlte Arbeitslosengeld, falls Sie Ihre Stelle verlieren. Allein vom Arbeitgeber getragen.",
    "Financiert de werkloosheidsverzekering: de uitkeringen van France Travail als u uw baan verliest. Enkel ten laste van de werkgever.",
    "Finanzia l’assicurazione contro la disoccupazione: le indennità versate da France Travail se perdete il lavoro. A carico del solo datore.",
    "Financia el seguro de desempleo: las prestaciones abonadas por France Travail si pierde su empleo. A cargo exclusivo de la empresa."
  ],
  "AGS": [
    "Garantit le paiement de vos salaires si votre employeur fait faillite. Payée par l’employeur seul.",
    "Guarantees payment of your wages if your employer goes bankrupt. Paid by the employer only.",
    "Garantiert die Zahlung Ihrer Löhne bei Insolvenz Ihres Arbeitgebers. Allein vom Arbeitgeber getragen.",
    "Waarborgt de betaling van uw loon als uw werkgever failliet gaat. Enkel ten laste van de werkgever.",
    "Garantisce il pagamento dei salari se il datore fallisce. A carico del solo datore.",
    "Garantiza el pago de sus salarios si su empresa quiebra. A cargo exclusivo de la empresa."
  ],
  "AGIRC_ARRCO_T1": [
    "Votre retraite complémentaire, sur la partie du salaire jusqu’au plafond. Partagée entre vous et l’employeur, elle vous achète des points de retraite.",
    "Your supplementary pension, on the part of pay up to the ceiling. Shared between you and the employer, it buys you pension points.",
    "Ihre Zusatzrente auf den Lohnanteil bis zur Grenze. Zwischen Ihnen und dem Arbeitgeber geteilt, kauft sie Ihnen Rentenpunkte.",
    "Uw aanvullend pensioen, op het deel van het loon tot het plafond. Gedeeld tussen u en de werkgever, koopt het u pensioenpunten.",
    "La vostra pensione complementare, sulla parte di retribuzione fino al massimale. Ripartita tra voi e il datore, vi acquista punti di pensione.",
    "Su pensión complementaria, sobre la parte del salario hasta el tope. Repartida entre usted y la empresa, le compra puntos de jubilación."
  ],
  "AGIRC_ARRCO_T2": [
    "Retraite complémentaire sur la partie du salaire au-dessus du plafond, à un taux plus élevé. Elle vous achète aussi des points de retraite.",
    "Supplementary pension on the part of pay above the ceiling, at a higher rate. It also buys you pension points.",
    "Zusatzrente auf den Lohnanteil oberhalb der Grenze, zu einem höheren Satz. Auch sie kauft Ihnen Rentenpunkte.",
    "Aanvullend pensioen op het deel van het loon boven het plafond, tegen een hoger tarief. Ook dit koopt u pensioenpunten.",
    "Pensione complementare sulla parte di retribuzione oltre il massimale, con un’aliquota più alta. Anche questa vi acquista punti di pensione.",
    "Pensión complementaria sobre la parte del salario por encima del tope, a un tipo más alto. También le compra puntos de jubilación."
  ],
  "AGIRC_ARRCO_CEG_T1": [
    "Contribution d’équilibre général : elle finance l’équilibre de la retraite complémentaire Agirc-Arrco, mais ne vous donne aucun point.",
    "General balancing contribution: it funds the balance of the Agirc-Arrco supplementary pension but gives you no points.",
    "Allgemeiner Ausgleichsbeitrag: Er finanziert das Gleichgewicht der Zusatzrente Agirc-Arrco, bringt Ihnen aber keine Punkte.",
    "Algemene evenwichtsbijdrage: ze financiert het evenwicht van het aanvullend pensioen Agirc-Arrco, maar levert u geen punten op.",
    "Contributo di equilibrio generale: finanzia l’equilibrio della pensione complementare Agirc-Arrco, ma non vi dà alcun punto.",
    "Contribución de equilibrio general: financia el equilibrio de la pensión complementaria Agirc-Arrco, pero no le da ningún punto."
  ],
  "AGIRC_ARRCO_CEG_T2": [
    "La même contribution d’équilibre, sur la partie du salaire au-dessus du plafond. Elle ne vous donne aucun point.",
    "The same balancing contribution, on the part of pay above the ceiling. It gives you no points.",
    "Derselbe Ausgleichsbeitrag auf den Lohnanteil oberhalb der Grenze. Er bringt Ihnen keine Punkte.",
    "Dezelfde evenwichtsbijdrage, op het deel van het loon boven het plafond. Ze levert u geen punten op.",
    "Lo stesso contributo di equilibrio, sulla parte di retribuzione oltre il massimale. Non vi dà alcun punto.",
    "La misma contribución de equilibrio, sobre la parte del salario por encima del tope. No le da ningún punto."
  ],
  "AGIRC_ARRCO_CET_T1": [
    "Contribution d’équilibre technique : due seulement si votre salaire dépasse le plafond, elle porte alors sur tout le salaire. Aucun point en échange.",
    "Technical balancing contribution: due only if your pay exceeds the ceiling, it then applies to the whole salary. No points in return.",
    "Technischer Ausgleichsbeitrag: nur fällig, wenn Ihr Lohn die Grenze übersteigt; dann auf den gesamten Lohn. Keine Punkte als Gegenleistung.",
    "Technische evenwichtsbijdrage: alleen verschuldigd als uw loon het plafond overschrijdt, en dan op het hele loon. Geen punten in ruil.",
    "Contributo di equilibrio tecnico: dovuto solo se la retribuzione supera il massimale, si applica allora all’intero salario. Nessun punto in cambio.",
    "Contribución de equilibrio técnico: solo se debe si su salario supera el tope, y entonces se aplica a todo el salario. Ningún punto a cambio."
  ],
  "AGIRC_ARRCO_CET_T2": [
    "La même contribution d’équilibre technique, sur la partie du salaire au-dessus du plafond. Aucun point en échange.",
    "The same technical balancing contribution, on the part of pay above the ceiling. No points in return.",
    "Derselbe technische Ausgleichsbeitrag auf den Lohnanteil oberhalb der Grenze. Keine Punkte als Gegenleistung.",
    "Dezelfde technische evenwichtsbijdrage, op het deel van het loon boven het plafond. Geen punten in ruil.",
    "Lo stesso contributo di equilibrio tecnico, sulla parte di retribuzione oltre il massimale. Nessun punto in cambio.",
    "La misma contribución de equilibrio técnico, sobre la parte del salario por encima del tope. Ningún punto a cambio."
  ],
  "APEC": [
    "Cotisation des cadres à l’Apec, l’association qui accompagne les cadres et les jeunes diplômés dans leur carrière. Partagée entre vous et l’employeur.",
    "Executives’ contribution to Apec, the association that supports executives and young graduates in their careers. Shared between you and the employer.",
    "Beitrag der Führungskräfte an die Apec, den Verband, der Führungskräfte und junge Absolventen in ihrer Laufbahn begleitet. Zwischen Ihnen und dem Arbeitgeber geteilt.",
    "Bijdrage van kaderleden aan de Apec, de vereniging die kaderleden en jonge afgestudeerden in hun loopbaan begeleidt. Gedeeld tussen u en de werkgever.",
    "Contributo dei quadri all’Apec, l’associazione che accompagna quadri e giovani laureati nella carriera. Ripartito tra voi e il datore.",
    "Cotización de los directivos a la Apec, la asociación que acompaña a directivos y jóvenes titulados en su carrera. Repartida entre usted y la empresa."
  ],
  "PREVOYANCE_CADRE_MIN": [
    "Prévoyance obligatoire des cadres, payée par l’employeur : elle finance notamment un capital versé à vos proches en cas de décès.",
    "Mandatory provident cover for executives, paid by the employer: it notably funds a lump sum paid to your relatives in the event of death.",
    "Pflichtvorsorge für Führungskräfte, vom Arbeitgeber getragen: Sie finanziert insbesondere ein Kapital für Ihre Angehörigen im Todesfall.",
    "Verplichte voorzorg voor kaderleden, betaald door de werkgever: ze financiert onder meer een kapitaal voor uw naasten bij overlijden.",
    "Previdenza obbligatoria dei quadri, a carico del datore: finanzia in particolare un capitale versato ai vostri familiari in caso di decesso.",
    "Previsión obligatoria de los directivos, a cargo de la empresa: financia en particular un capital para sus allegados en caso de fallecimiento."
  ],
  "CSG_DEDUCTIBLE": [
    "Contribution sociale généralisée : un impôt qui finance la Sécurité sociale (santé, famille, autonomie), sans ouvrir de droits. Cette part diminue votre revenu imposable.",
    "General social contribution: a tax funding social security (health, family, long-term care), without creating entitlements. This part reduces your taxable income.",
    "Allgemeiner Sozialbeitrag: eine Abgabe zur Finanzierung der Sozialversicherung (Gesundheit, Familie, Pflege), ohne Ansprüche zu begründen. Dieser Teil senkt Ihr steuerpflichtiges Einkommen.",
    "Algemene sociale bijdrage: een heffing die de sociale zekerheid financiert (gezondheid, gezin, zelfredzaamheid), zonder rechten te openen. Dit deel verlaagt uw belastbaar inkomen.",
    "Contributo sociale generalizzato: un’imposta che finanzia la sicurezza sociale (salute, famiglia, autonomia), senza generare diritti. Questa parte riduce il reddito imponibile.",
    "Contribución social generalizada: un impuesto que financia la seguridad social (salud, familia, autonomía), sin generar derechos. Esta parte reduce su renta imponible."
  ],
  "CSG_NON_DEDUCTIBLE": [
    "Autre part de la CSG : retenue sur votre salaire mais imposable. Vous payez donc l’impôt sur une somme que vous ne touchez pas.",
    "The other part of CSG: deducted from your pay but taxable. You therefore pay tax on money you do not receive.",
    "Der andere Teil der CSG: vom Lohn einbehalten, aber steuerpflichtig. Sie zahlen also Steuer auf Geld, das Sie nicht erhalten.",
    "Het andere deel van de CSG: ingehouden op uw loon maar belastbaar. U betaalt dus belasting op geld dat u niet ontvangt.",
    "L’altra parte della CSG: trattenuta sul salario ma imponibile. Pagate quindi l’imposta su una somma che non incassate.",
    "La otra parte de la CSG: retenida de su salario pero imponible. Paga por tanto impuestos sobre un dinero que no cobra."
  ],
  "CRDS": [
    "Contribution au remboursement de la dette sociale : elle rembourse les déficits passés de la Sécurité sociale. Retenue sur votre salaire, elle reste imposable.",
    "Contribution to repaying the social debt: it repays social security’s past deficits. Deducted from your pay, it remains taxable.",
    "Beitrag zur Tilgung der Sozialschuld: Er tilgt frühere Defizite der Sozialversicherung. Vom Lohn einbehalten, bleibt er steuerpflichtig.",
    "Bijdrage tot aflossing van de sociale schuld: ze lost de vroegere tekorten van de sociale zekerheid af. Ingehouden op uw loon, blijft ze belastbaar.",
    "Contributo al rimborso del debito sociale: rimborsa i deficit passati della sicurezza sociale. Trattenuto sul salario, resta imponibile.",
    "Contribución al reembolso de la deuda social: reembolsa los déficits pasados de la seguridad social. Retenida de su salario, sigue siendo imponible."
  ],
  "CSG_CRDS_HS": [
    "CSG et CRDS sur vos heures supplémentaires ou complémentaires. Ces heures échappent à l’impôt sur le revenu, mais pas leur CSG/CRDS : elle est retenue sur votre salaire et reste imposable.",
    "CSG and CRDS on your overtime or additional hours. Those hours escape income tax, but their CSG/CRDS does not: it is deducted from your pay and remains taxable.",
    "CSG und CRDS auf Ihre Über- oder Mehrstunden. Diese Stunden sind einkommensteuerfrei, ihre CSG/CRDS nicht: Sie wird vom Lohn einbehalten und bleibt steuerpflichtig.",
    "CSG en CRDS op uw overuren of meeruren. Die uren ontsnappen aan de inkomstenbelasting, hun CSG/CRDS niet: ze wordt ingehouden op uw loon en blijft belastbaar.",
    "CSG e CRDS sulle vostre ore straordinarie o supplementari. Queste ore sfuggono all’imposta sul reddito, ma non la loro CSG/CRDS: è trattenuta sul salario e resta imponibile.",
    "CSG y CRDS sobre sus horas extraordinarias o complementarias. Esas horas escapan al impuesto sobre la renta, pero no su CSG/CRDS: se retiene de su salario y sigue siendo imponible."
  ],
  "REDUCTION_FILLON": [
    "Réduction de cotisations accordée à l’employeur sur les salaires modestes : plus le salaire est proche du SMIC, plus elle est forte. Elle ne change ni votre net ni vos droits.",
    "Contribution reduction granted to the employer on modest wages: the closer pay is to the minimum wage, the larger it is. It changes neither your net pay nor your entitlements.",
    "Beitragsermäßigung für den Arbeitgeber bei niedrigen Löhnen: Je näher der Lohn am Mindestlohn liegt, desto höher fällt sie aus. Sie ändert weder Ihr Netto noch Ihre Ansprüche.",
    "Bijdrageverlaging voor de werkgever op lage lonen: hoe dichter het loon bij het minimumloon ligt, hoe groter ze is. Ze verandert noch uw netto noch uw rechten.",
    "Riduzione dei contributi concessa al datore sui salari modesti: più la retribuzione è vicina al salario minimo, più è forte. Non cambia né il netto né i diritti.",
    "Reducción de cotizaciones concedida a la empresa sobre los salarios modestos: cuanto más cerca del salario mínimo, mayor es. No cambia ni su neto ni sus derechos."
  ],
  "REDUC_SAL_HS": [
    "Vos heures supplémentaires sont allégées d’une partie de vos cotisations retraite : cette réduction augmente votre net.",
    "Your overtime carries lower pension contributions: this reduction increases your net pay.",
    "Auf Ihre Überstunden fallen geringere Rentenbeiträge an: Diese Ermäßigung erhöht Ihr Netto.",
    "Op uw overuren worden minder pensioenbijdragen ingehouden: deze vermindering verhoogt uw netto.",
    "Sugli straordinari si pagano meno contributi pensionistici: questa riduzione aumenta il netto.",
    "Sus horas extra soportan menos cotizaciones de jubilación: esta reducción aumenta su neto."
  ],
  "DFP_HS": [
    "Déduction accordée à l’employeur pour chaque heure supplémentaire, dans les entreprises de moins de 250 salariés. Elle ne change pas votre net.",
    "Deduction granted to the employer for each overtime hour, in companies with fewer than 250 employees. It does not change your net pay.",
    "Abzug für den Arbeitgeber je Überstunde in Unternehmen mit weniger als 250 Beschäftigten. Er ändert Ihr Netto nicht.",
    "Aftrek voor de werkgever per overuur, in ondernemingen met minder dan 250 werknemers. Hij verandert uw netto niet.",
    "Deduzione concessa al datore per ogni ora di straordinario, nelle imprese con meno di 250 dipendenti. Non cambia il netto.",
    "Deducción concedida a la empresa por cada hora extra, en las empresas de menos de 250 trabajadores. No cambia su neto."
  ],
  "AIDE_POSTE_EA": [
    "Aide de l’État versée à l’entreprise adaptée pour chaque poste occupé par un travailleur handicapé. Elle réduit le coût pour l’employeur, pas votre salaire.",
    "State aid paid to the adapted company for each job held by a disabled worker. It lowers the employer’s cost, not your pay.",
    "Staatliche Hilfe an das Inklusionsunternehmen für jeden mit einer behinderten Person besetzten Arbeitsplatz. Sie senkt die Kosten des Arbeitgebers, nicht Ihren Lohn.",
    "Staatssteun aan het aangepast bedrijf voor elke betrekking ingevuld door een werknemer met een handicap. Ze verlaagt de kost voor de werkgever, niet uw loon.",
    "Aiuto dello Stato versato all’impresa adattata per ogni posto occupato da un lavoratore disabile. Riduce il costo per il datore, non il salario.",
    "Ayuda del Estado abonada a la empresa adaptada por cada puesto ocupado por un trabajador con discapacidad. Reduce el coste para la empresa, no su salario."
  ],
  "ESAT_AIDE_POSTE": [
    "Aide de l’État qui finance une partie de la rémunération garantie du travailleur d’ESAT.",
    "State aid funding part of the guaranteed pay of the ESAT worker.",
    "Staatliche Hilfe, die einen Teil der garantierten Vergütung des ESAT-Beschäftigten finanziert.",
    "Staatssteun die een deel van de gewaarborgde vergoeding van de ESAT-werknemer financiert.",
    "Aiuto dello Stato che finanzia una parte della retribuzione garantita del lavoratore di ESAT.",
    "Ayuda del Estado que financia una parte de la remuneración garantizada del trabajador del ESAT."
  ],
  "ESAT_COMPENSATION": [
    "L’État rembourse à l’ESAT les cotisations dues sur la part de rémunération qu’il finance.",
    "The State reimburses the ESAT for the contributions due on the share of pay it funds.",
    "Der Staat erstattet dem ESAT die Beiträge auf den von ihm finanzierten Vergütungsanteil.",
    "De Staat betaalt het ESAT de bijdragen terug op het deel van de vergoeding dat hij financiert.",
    "Lo Stato rimborsa all’ESAT i contributi dovuti sulla parte di retribuzione che finanzia.",
    "El Estado reembolsa al ESAT las cotizaciones debidas sobre la parte de la remuneración que financia."
  ],
  "FPT_CNRACL": [
    "Votre retraite de fonctionnaire territorial ou hospitalier (CNRACL), calculée sur le traitement indiciaire. Partagée entre vous et la collectivité.",
    "Your pension as a local or hospital civil servant (CNRACL), based on index-linked pay. Shared between you and the public employer.",
    "Ihre Rente als kommunaler oder Krankenhausbeamter (CNRACL), berechnet auf das Grundgehalt nach Index. Zwischen Ihnen und dem Dienstherrn geteilt.",
    "Uw pensioen als lokaal of ziekenhuisambtenaar (CNRACL), berekend op de geïndexeerde wedde. Gedeeld tussen u en de overheidswerkgever.",
    "La vostra pensione di funzionario territoriale od ospedaliero (CNRACL), calcolata sul trattamento indiciario. Ripartita tra voi e l’ente.",
    "Su pensión de funcionario territorial u hospitalario (CNRACL), calculada sobre el sueldo indiciario. Repartida entre usted y la administración."
  ],
  "FPT_MALADIE": [
    "Assurance maladie, maternité, invalidité et décès des fonctionnaires, payée par la collectivité.",
    "Health, maternity, disability and death insurance for civil servants, paid by the public employer.",
    "Kranken-, Mutterschafts-, Invaliditäts- und Todesfallversicherung der Beamten, vom Dienstherrn getragen.",
    "Verzekering ziekte, moederschap, invaliditeit en overlijden van ambtenaren, betaald door de overheidswerkgever.",
    "Assicurazione malattia, maternità, invalidità e decesso dei funzionari, a carico dell’ente.",
    "Seguro de enfermedad, maternidad, invalidez y fallecimiento de los funcionarios, a cargo de la administración."
  ],
  "FPT_ATIACL": [
    "Finance l’allocation versée aux agents restés en fonction après un accident de service ou une maladie professionnelle. Payée par la collectivité.",
    "Funds the allowance paid to staff who remain in post after a work accident or occupational disease. Paid by the public employer.",
    "Finanziert die Zulage für Bedienstete, die nach einem Dienstunfall oder einer Berufskrankheit im Dienst bleiben. Vom Dienstherrn getragen.",
    "Financiert de toelage voor personeelsleden die na een arbeidsongeval of beroepsziekte in dienst blijven. Betaald door de overheidswerkgever.",
    "Finanzia l’indennità versata agli agenti rimasti in servizio dopo un infortunio di servizio o una malattia professionale. A carico dell’ente.",
    "Financia la prestación abonada a los agentes que siguen en servicio tras un accidente de servicio o una enfermedad profesional. A cargo de la administración."
  ],
  "FPT_CNFPT": [
    "Finance la formation des agents territoriaux par le Centre national de la fonction publique territoriale. Payée par la collectivité.",
    "Funds training for local government staff by the national local civil service centre (CNFPT). Paid by the public employer.",
    "Finanziert die Fortbildung der Kommunalbediensteten durch das nationale Zentrum (CNFPT). Vom Dienstherrn getragen.",
    "Financiert de opleiding van het lokale overheidspersoneel door het nationaal centrum (CNFPT). Betaald door de overheidswerkgever.",
    "Finanzia la formazione degli agenti territoriali da parte del centro nazionale (CNFPT). A carico dell’ente.",
    "Financia la formación de los agentes territoriales por el centro nacional (CNFPT). A cargo de la administración."
  ],
  "FPT_CSA": [
    "Contribution solidarité autonomie : finance l’accompagnement des personnes âgées et handicapées. Payée par l’employeur.",
    "Solidarity contribution for autonomy: funds support for elderly and disabled people. Paid by the employer.",
    "Solidaritätsbeitrag für Selbstständigkeit: finanziert die Unterstützung älterer und behinderter Menschen. Vom Arbeitgeber getragen.",
    "Solidariteitsbijdrage voor zelfredzaamheid: financiert de ondersteuning van ouderen en personen met een handicap. Betaald door de werkgever.",
    "Contributo di solidarietà per l’autonomia: finanzia l’assistenza a anziani e disabili. A carico del datore.",
    "Contribución de solidaridad para la autonomía: financia la atención a personas mayores y con discapacidad. A cargo de la empresa."
  ],
  "FPT_FNAL": [
    "Fonds national d’aide au logement : finance les aides au logement. Payée par l’employeur.",
    "National housing aid fund: funds housing benefits. Paid by the employer.",
    "Nationaler Wohngeldfonds: finanziert das Wohngeld. Vom Arbeitgeber getragen.",
    "Nationaal fonds voor huisvestingssteun: financiert de huurtoelagen. Betaald door de werkgever.",
    "Fondo nazionale per l’aiuto all’alloggio: finanzia gli aiuti per la casa. A carico del datore.",
    "Fondo nacional de ayuda a la vivienda: financia las ayudas a la vivienda. A cargo de la empresa."
  ],
};

/** Phrase « en clair » d'un code, ou '' si le code n'en a pas. */
export function enClair(code, lang) {
  const row = EN_CLAIR[code];
  return row ? (row[IDX[lang] ?? 0] ?? row[0]) : '';
}
