//! Jours fériés légaux français (code du travail, art. L3133-1) : dates fixes
//! et dates mobiles liées à Pâques (lundi de Pâques, Ascension, lundi de
//! Pentecôte), calculées par le computus grégorien (algorithme de
//! Meeus/Jones/Butcher). Module purement calendaire — la présentation
//! (icônes, couleurs) vit côté TUI.

use crate::date::{self, Date, Duration};

/// Une fête légale française.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Holiday {
    /// 1er janvier — Jour de l'an.
    NewYear,
    /// Lundi de Pâques (mobile : dimanche de Pâques + 1 jour).
    EasterMonday,
    /// 1er mai — Fête du travail.
    LabourDay,
    /// 8 mai — Victoire 1945.
    Victory1945,
    /// Ascension (mobile : Pâques + 39 jours, un jeudi).
    Ascension,
    /// Lundi de Pentecôte (mobile : Pâques + 50 jours).
    PentecostMonday,
    /// 14 juillet — Fête nationale.
    NationalDay,
    /// 15 août — Assomption.
    Assumption,
    /// 1er novembre — Toussaint.
    AllSaints,
    /// 11 novembre — Armistice 1918.
    Armistice,
    /// 25 décembre — Noël.
    Christmas,
}

/// Les 11 fêtes légales, dans l'ordre chronologique moyen.
pub const ALL: [Holiday; 11] = [
    Holiday::NewYear,
    Holiday::EasterMonday,
    Holiday::LabourDay,
    Holiday::Victory1945,
    Holiday::Ascension,
    Holiday::PentecostMonday,
    Holiday::NationalDay,
    Holiday::Assumption,
    Holiday::AllSaints,
    Holiday::Armistice,
    Holiday::Christmas,
];

impl Holiday {
    /// Clé i18n du nom de la fête (locales/*.ftl, préfixe `holiday-`).
    pub fn name_key(&self) -> &'static str {
        match self {
            Holiday::NewYear => "holiday-newyear",
            Holiday::EasterMonday => "holiday-easter-monday",
            Holiday::LabourDay => "holiday-labour-day",
            Holiday::Victory1945 => "holiday-victory-1945",
            Holiday::Ascension => "holiday-ascension",
            Holiday::PentecostMonday => "holiday-pentecost-monday",
            Holiday::NationalDay => "holiday-national-day",
            Holiday::Assumption => "holiday-assumption",
            Holiday::AllSaints => "holiday-all-saints",
            Holiday::Armistice => "holiday-armistice",
            Holiday::Christmas => "holiday-christmas",
        }
    }

    /// Date de la fête pour l'année `year` (computus pour les mobiles).
    pub fn date_in(&self, year: i32) -> Date {
        let fixed = |m: u32, d: u32| date::ymd_i32(year, m, d).expect("date fixe valide");
        match self {
            Holiday::NewYear => fixed(1, 1),
            Holiday::LabourDay => fixed(5, 1),
            Holiday::Victory1945 => fixed(5, 8),
            Holiday::NationalDay => fixed(7, 14),
            Holiday::Assumption => fixed(8, 15),
            Holiday::AllSaints => fixed(11, 1),
            Holiday::Armistice => fixed(11, 11),
            Holiday::Christmas => fixed(12, 25),
            Holiday::EasterMonday => easter_sunday(year) + Duration::days(1),
            Holiday::Ascension => easter_sunday(year) + Duration::days(39),
            Holiday::PentecostMonday => easter_sunday(year) + Duration::days(50),
        }
    }
}

/// Dimanche de Pâques grégorien pour l'année `year` — algorithme de
/// Meeus/Jones/Butcher (valable pour toutes les années grégoriennes).
pub fn easter_sunday(year: i32) -> Date {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    date::ymd_i32(year, month as u32, day as u32).expect("computus donne une date valide")
}

/// La fête légale tombant le jour `d`, s'il y en a une.
pub fn holiday_on(d: Date) -> Option<Holiday> {
    ALL.iter().copied().find(|h| h.date_in(d.year()) == d)
}

/// Les 11 fêtes de l'année `year`, triées par date croissante.
pub fn holidays_of_year(year: i32) -> Vec<(Date, Holiday)> {
    let mut v: Vec<(Date, Holiday)> = ALL.iter().map(|h| (h.date_in(year), *h)).collect();
    v.sort_by_key(|(d, _)| *d);
    v
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn ymd(y: i32, m: u32, d: u32) -> Date {
        date::ymd_i32(y, m, d).unwrap()
    }

    #[test]
    fn computus_matches_known_easter_sundays() {
        // Dates de référence (dimanches de Pâques grégoriens).
        for (year, m, d) in [
            (1900, 4, 15),
            (2000, 4, 23),
            (2024, 3, 31),
            (2025, 4, 20),
            (2026, 4, 5),
            (2027, 3, 28),
            (2028, 4, 16),
            (2038, 4, 25),
        ] {
            assert_eq!(easter_sunday(year), ymd(year, m, d), "Pâques {year}");
        }
    }

    #[test]
    fn movable_holidays_follow_easter() {
        // 2026 : Pâques = 5 avril (dimanche).
        assert_eq!(Holiday::EasterMonday.date_in(2026), ymd(2026, 4, 6));
        assert_eq!(Holiday::Ascension.date_in(2026), ymd(2026, 5, 14)); // jeudi
        assert_eq!(Holiday::PentecostMonday.date_in(2026), ymd(2026, 5, 25));
        // 2025 : Pâques = 20 avril.
        assert_eq!(Holiday::EasterMonday.date_in(2025), ymd(2025, 4, 21));
        assert_eq!(Holiday::Ascension.date_in(2025), ymd(2025, 5, 29));
        assert_eq!(Holiday::PentecostMonday.date_in(2025), ymd(2025, 6, 9));
    }

    #[test]
    fn fixed_holidays_are_fixed() {
        assert_eq!(Holiday::NewYear.date_in(2026), ymd(2026, 1, 1));
        assert_eq!(Holiday::LabourDay.date_in(2026), ymd(2026, 5, 1));
        assert_eq!(Holiday::Victory1945.date_in(2026), ymd(2026, 5, 8));
        assert_eq!(Holiday::NationalDay.date_in(2026), ymd(2026, 7, 14));
        assert_eq!(Holiday::Assumption.date_in(2026), ymd(2026, 8, 15));
        assert_eq!(Holiday::AllSaints.date_in(2026), ymd(2026, 11, 1));
        assert_eq!(Holiday::Armistice.date_in(2026), ymd(2026, 11, 11));
        assert_eq!(Holiday::Christmas.date_in(2026), ymd(2026, 12, 25));
    }

    #[test]
    fn holiday_on_detects_and_ignores() {
        assert_eq!(holiday_on(ymd(2026, 12, 25)), Some(Holiday::Christmas));
        assert_eq!(holiday_on(ymd(2026, 4, 6)), Some(Holiday::EasterMonday));
        assert_eq!(holiday_on(ymd(2026, 5, 14)), Some(Holiday::Ascension));
        assert_eq!(holiday_on(ymd(2026, 12, 24)), None); // réveillon : pas férié
        assert_eq!(holiday_on(ymd(2026, 7, 13)), None);
        // Une date mobile ne doit pas répondre pour une autre année.
        assert_eq!(holiday_on(ymd(2027, 4, 6)), None); // lundi de Pâques 2027 = 29 mars
        assert_eq!(holiday_on(ymd(2027, 3, 29)), Some(Holiday::EasterMonday));
    }

    #[test]
    fn holidays_of_year_has_eleven_sorted_entries() {
        let v = holidays_of_year(2026);
        assert_eq!(v.len(), 11);
        assert!(v.windows(2).all(|w| w[0].0 < w[1].0), "tri strict: {v:?}");
        assert_eq!(v.first().unwrap().1, Holiday::NewYear);
        assert_eq!(v.last().unwrap().1, Holiday::Christmas);
        // Toutes les variantes sont présentes.
        for h in ALL {
            assert!(v.iter().any(|(_, x)| *x == h), "{h:?} manquante");
        }
    }

    #[test]
    fn name_keys_are_stable() {
        assert_eq!(Holiday::Christmas.name_key(), "holiday-christmas");
        assert_eq!(Holiday::EasterMonday.name_key(), "holiday-easter-monday");
    }
}
