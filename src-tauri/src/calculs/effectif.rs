//! Effectif de l'entreprise — une seule lecture pour tout le moteur.
//!
//! Plusieurs règles françaises dépendent de l'effectif, chacune avec son seuil
//! daté : déduction forfaitaire des heures supplémentaires (20 et 250), FNAL et
//! donc coefficient de la réduction générale (20 jusqu'en 2019, 50 depuis 2020,
//! en base sous `FNAL_SEUIL_EFFECTIF`). Le champ `Salarie::effectif` porte donc
//! un NOMBRE de salariés (« 43 ») ; chaque règle compare ce nombre à son seuil.
//! C'est l'effectif moyen annuel de l'année civile précédente, au centième
//! inférieur, après neutralisation des franchissements de seuil (5 années
//! civiles consécutives, CSS L130-1) : BOSS, rubrique Effectif (01/12/2026).
//!
//! Les liens partagés et les paramètres enregistrés avant décembre 2026
//! portaient une tranche (« moins20 », « 20_249 », « 250p ») : elle est lue
//! comme la borne basse de la tranche, sauf « moins20 », lue comme le défaut.
//! « 20_249 » reste ainsi sous le seuil de 50, comme il l'était déjà pour le
//! FNAL de la fonction publique.

/// Effectif retenu quand rien n'est saisi : une petite entreprise, sous tous
/// les seuils (le comportement historique du simulateur).
pub const EFFECTIF_DEFAUT: u32 = 10;

/// Nombre de salariés lu dans le champ `effectif` du salarié.
pub fn nombre(effectif: Option<&str>) -> u32 {
    let Some(v) = effectif.map(str::trim).filter(|v| !v.is_empty()) else {
        return EFFECTIF_DEFAUT;
    };
    match v {
        "moins20" => EFFECTIF_DEFAUT,
        "20_249"  => 20,
        "250p"    => 250,
        // Effectif moyen annuel arrondi au centième (BOSS Effectif §110) : la
        // partie entière suffit, les seuils étant entiers (49,99 < 50).
        _ => v.replace(',', ".").parse::<f64>().ok()
            .filter(|n| n.is_finite() && *n >= 1.0)
            .map(|n| n.floor().min(f64::from(u32::MAX)) as u32)
            .unwrap_or(EFFECTIF_DEFAUT),
    }
}

/// Vrai si l'effectif atteint le seuil (« au moins `seuil` salariés »).
pub fn au_moins(effectif: Option<&str>, seuil: u32) -> bool {
    nombre(effectif) >= seuil
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_un_nombre() {
        assert_eq!(nombre(Some("43")), 43);
        assert_eq!(nombre(Some(" 250 ")), 250);
    }

    #[test]
    fn lit_un_effectif_moyen_decimal() {
        // BOSS Effectif §110 : 3,91 ; 49,99 reste sous 50.
        assert_eq!(nombre(Some("3,91")), 3);
        assert!(!au_moins(Some("49.99"), 50));
        assert!(au_moins(Some("50,00"), 50));
    }

    #[test]
    fn lit_les_anciennes_tranches() {
        assert_eq!(nombre(Some("moins20")), EFFECTIF_DEFAUT);
        assert_eq!(nombre(Some("20_249")), 20);
        assert_eq!(nombre(Some("250p")), 250);
        assert!(!au_moins(Some("20_249"), 50));
    }

    #[test]
    fn repli_sur_le_defaut() {
        assert_eq!(nombre(None), EFFECTIF_DEFAUT);
        assert_eq!(nombre(Some("")), EFFECTIF_DEFAUT);
        assert_eq!(nombre(Some("0")), EFFECTIF_DEFAUT);
        assert_eq!(nombre(Some("beaucoup")), EFFECTIF_DEFAUT);
    }
}
