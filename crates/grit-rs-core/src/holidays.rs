//! Jours fériés légaux par pays : dates fixes, dates mobiles liées à Pâques
//! (computus grégorien, algorithme de Meeus/Jones/Butcher) et dates du type
//! « n-ième lundi du mois » / « dernier lundi du mois » (bank holidays UK,
//! fêtes fédérales US). Module purement calendaire — la présentation
//! (icônes, couleurs) vit côté TUI.
//!
//! Pays supportés : France (11 fêtes légales, art. L3133-1), Royaume-Uni
//! (bank holidays Angleterre & Pays de Galles), États-Unis (fêtes fédérales),
//! Japon (16 国民の祝日).
//! Limitation v1 : pas de jour de report (« substitute day » UK, « observed
//! day » US, 振替休日 JP) ni de jour intercalaire (国民の休日 JP) — l'icône
//! marque la date réelle de la fête. Équinoxes JP : approximation
//! astronomique usuelle (±1 jour sur 1900–2150). Anniversaire de l'empereur :
//! 23 février figé (empereur régnant) — à revoir en cas de succession.

use crate::date::{self, Date, Duration, Weekday};

/// Un pays dont on connaît les jours fériés.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Country {
    /// France.
    France,
    /// Royaume-Uni (Angleterre & Pays de Galles).
    Uk,
    /// États-Unis (fêtes fédérales).
    Us,
    /// Japon (国民の祝日).
    Japan,
}

impl Country {
    /// Tous les pays supportés, dans l'ordre de cycle des settings.
    pub const ALL: [Country; 4] = [Country::France, Country::Uk, Country::Us, Country::Japan];

    /// Code stocké dans le meta `holiday_country` ("fr" | "uk" | "us" | "jp").
    pub fn as_str(&self) -> &'static str {
        match self {
            Country::France => "fr",
            Country::Uk => "uk",
            Country::Us => "us",
            Country::Japan => "jp",
        }
    }

    /// Parse le code meta ; défaut France si inconnu.
    pub fn from_meta(s: &str) -> Country {
        match s {
            "uk" => Country::Uk,
            "us" => Country::Us,
            "jp" => Country::Japan,
            _ => Country::France,
        }
    }

    /// Clé i18n du nom du pays (settings).
    pub fn name_key(&self) -> &'static str {
        match self {
            Country::France => "country-france",
            Country::Uk => "country-uk",
            Country::Us => "country-us",
            Country::Japan => "country-japan",
        }
    }

    /// Pays suivant dans le cycle des settings.
    pub fn next(&self) -> Country {
        match self {
            Country::France => Country::Uk,
            Country::Uk => Country::Us,
            Country::Us => Country::Japan,
            Country::Japan => Country::France,
        }
    }
}

/// Un jour férié. Les variantes partagées entre pays (NewYear, Christmas,
/// EasterMonday) n'apparaissent que dans les pays listés par
/// [`Holiday::countries`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Holiday {
    /// 1er janvier — commun FR/UK/US.
    NewYear,
    /// 25 décembre — commun FR/UK/US.
    Christmas,
    /// Lundi de Pâques (Pâques + 1) — commun FR/UK.
    EasterMonday,
    // --- France ---
    /// 1er mai — Fête du travail.
    LabourDay,
    /// 8 mai — Victoire 1945.
    Victory1945,
    /// Ascension (Pâques + 39, un jeudi).
    Ascension,
    /// Lundi de Pentecôte (Pâques + 50).
    PentecostMonday,
    /// 14 juillet — Fête nationale.
    NationalDay,
    /// 15 août — Assomption.
    Assumption,
    /// 1er novembre — Toussaint.
    AllSaints,
    /// 11 novembre — Armistice 1918.
    Armistice,
    // --- Royaume-Uni ---
    /// Good Friday (Pâques − 2).
    GoodFriday,
    /// Early May bank holiday (1er lundi de mai).
    UkEarlyMay,
    /// Spring bank holiday (dernier lundi de mai).
    UkSpringBank,
    /// Summer bank holiday (dernier lundi d'août, Angleterre & Galles).
    UkSummerBank,
    /// Boxing Day (26 décembre).
    BoxingDay,
    // --- États-Unis ---
    /// Martin Luther King Day (3e lundi de janvier).
    UsMlk,
    /// Presidents Day (3e lundi de février).
    UsPresidents,
    /// Memorial Day (dernier lundi de mai).
    UsMemorial,
    /// Juneteenth (19 juin).
    UsJuneteenth,
    /// Independence Day (4 juillet).
    UsIndependence,
    /// Labor Day (1er lundi de septembre).
    UsLabor,
    /// Columbus Day (2e lundi d'octobre).
    UsColumbus,
    /// Veterans Day (11 novembre).
    UsVeterans,
    /// Thanksgiving (4e jeudi de novembre).
    UsThanksgiving,
    // --- Japon (国民の祝日) ---
    /// 成人の日 — Coming of Age Day (2e lundi de janvier).
    JpComingOfAge,
    /// 建国記念の日 — National Foundation Day (11 février).
    JpNationalFoundation,
    /// 天皇誕生日 — Emperor's Birthday (23 février, empereur régnant).
    JpEmperorsBirthday,
    /// 春分の日 — Vernal Equinox Day (autour du 20 mars, approximation).
    JpVernalEquinox,
    /// 昭和の日 — Shōwa Day (29 avril).
    JpShowa,
    /// 憲法記念日 — Constitution Memorial Day (3 mai).
    JpConstitution,
    /// みどりの日 — Greenery Day (4 mai).
    JpGreenery,
    /// こどもの日 — Children's Day (5 mai).
    JpChildrens,
    /// 海の日 — Marine Day (3e lundi de juillet).
    JpMarine,
    /// 山の日 — Mountain Day (11 août).
    JpMountain,
    /// 敬老の日 — Respect for the Aged Day (3e lundi de septembre).
    JpRespectForAged,
    /// 秋分の日 — Autumnal Equinox Day (autour du 23 septembre, approximation).
    JpAutumnalEquinox,
    /// スポーツの日 — Sports Day (2e lundi d'octobre).
    JpSports,
    /// 文化の日 — Culture Day (3 novembre).
    JpCulture,
    /// 勤労感謝の日 — Labor Thanksgiving Day (23 novembre).
    JpLaborThanksgiving,
}

/// Toutes les variantes, tous pays confondus.
pub const ALL: &[Holiday] = &[
    Holiday::NewYear,
    Holiday::Christmas,
    Holiday::EasterMonday,
    Holiday::LabourDay,
    Holiday::Victory1945,
    Holiday::Ascension,
    Holiday::PentecostMonday,
    Holiday::NationalDay,
    Holiday::Assumption,
    Holiday::AllSaints,
    Holiday::Armistice,
    Holiday::GoodFriday,
    Holiday::UkEarlyMay,
    Holiday::UkSpringBank,
    Holiday::UkSummerBank,
    Holiday::BoxingDay,
    Holiday::UsMlk,
    Holiday::UsPresidents,
    Holiday::UsMemorial,
    Holiday::UsJuneteenth,
    Holiday::UsIndependence,
    Holiday::UsLabor,
    Holiday::UsColumbus,
    Holiday::UsVeterans,
    Holiday::UsThanksgiving,
    Holiday::JpComingOfAge,
    Holiday::JpNationalFoundation,
    Holiday::JpEmperorsBirthday,
    Holiday::JpVernalEquinox,
    Holiday::JpShowa,
    Holiday::JpConstitution,
    Holiday::JpGreenery,
    Holiday::JpChildrens,
    Holiday::JpMarine,
    Holiday::JpMountain,
    Holiday::JpRespectForAged,
    Holiday::JpAutumnalEquinox,
    Holiday::JpSports,
    Holiday::JpCulture,
    Holiday::JpLaborThanksgiving,
];

impl Holiday {
    /// Pays dans lesquels cette fête est observée.
    pub fn countries(&self) -> &'static [Country] {
        use Country::*;
        use Holiday::*;
        match self {
            NewYear => &[France, Uk, Us, Japan],
            Christmas => &[France, Uk, Us],
            EasterMonday => &[France, Uk],
            LabourDay | Victory1945 | Ascension | PentecostMonday | NationalDay | Assumption
            | AllSaints | Armistice => &[France],
            GoodFriday | UkEarlyMay | UkSpringBank | UkSummerBank | BoxingDay => &[Uk],
            UsMlk | UsPresidents | UsMemorial | UsJuneteenth | UsIndependence | UsLabor
            | UsColumbus | UsVeterans | UsThanksgiving => &[Us],
            JpComingOfAge | JpNationalFoundation | JpEmperorsBirthday | JpVernalEquinox
            | JpShowa | JpConstitution | JpGreenery | JpChildrens | JpMarine | JpMountain
            | JpRespectForAged | JpAutumnalEquinox | JpSports | JpCulture | JpLaborThanksgiving => {
                &[Japan]
            }
        }
    }

    /// Clé i18n du nom de la fête (locales/*.ftl, préfixe `holiday-`).
    pub fn name_key(&self) -> &'static str {
        use Holiday::*;
        match self {
            NewYear => "holiday-newyear",
            Christmas => "holiday-christmas",
            EasterMonday => "holiday-easter-monday",
            LabourDay => "holiday-labour-day",
            Victory1945 => "holiday-victory-1945",
            Ascension => "holiday-ascension",
            PentecostMonday => "holiday-pentecost-monday",
            NationalDay => "holiday-national-day",
            Assumption => "holiday-assumption",
            AllSaints => "holiday-all-saints",
            Armistice => "holiday-armistice",
            GoodFriday => "holiday-good-friday",
            UkEarlyMay => "holiday-uk-early-may",
            UkSpringBank => "holiday-uk-spring-bank",
            UkSummerBank => "holiday-uk-summer-bank",
            BoxingDay => "holiday-boxing-day",
            UsMlk => "holiday-us-mlk",
            UsPresidents => "holiday-us-presidents",
            UsMemorial => "holiday-us-memorial",
            UsJuneteenth => "holiday-us-juneteenth",
            UsIndependence => "holiday-us-independence",
            UsLabor => "holiday-us-labor",
            UsColumbus => "holiday-us-columbus",
            UsVeterans => "holiday-us-veterans",
            UsThanksgiving => "holiday-us-thanksgiving",
            JpComingOfAge => "holiday-jp-coming-of-age",
            JpNationalFoundation => "holiday-jp-national-foundation",
            JpEmperorsBirthday => "holiday-jp-emperors-birthday",
            JpVernalEquinox => "holiday-jp-vernal-equinox",
            JpShowa => "holiday-jp-showa",
            JpConstitution => "holiday-jp-constitution",
            JpGreenery => "holiday-jp-greenery",
            JpChildrens => "holiday-jp-childrens",
            JpMarine => "holiday-jp-marine",
            JpMountain => "holiday-jp-mountain",
            JpRespectForAged => "holiday-jp-respect-aged",
            JpAutumnalEquinox => "holiday-jp-autumnal-equinox",
            JpSports => "holiday-jp-sports",
            JpCulture => "holiday-jp-culture",
            JpLaborThanksgiving => "holiday-jp-labor-thanksgiving",
        }
    }

    /// Date de la fête pour l'année `year` (computus / règles de semaine).
    pub fn date_in(&self, year: i32) -> Date {
        use Holiday::*;
        let fixed = |m: u32, d: u32| date::ymd_i32(year, m, d).expect("date fixe valide");
        match self {
            NewYear => fixed(1, 1),
            Christmas => fixed(12, 25),
            EasterMonday => easter_sunday(year) + Duration::days(1),
            GoodFriday => easter_sunday(year) - Duration::days(2),
            LabourDay => fixed(5, 1),
            Victory1945 => fixed(5, 8),
            Ascension => easter_sunday(year) + Duration::days(39),
            PentecostMonday => easter_sunday(year) + Duration::days(50),
            NationalDay => fixed(7, 14),
            Assumption => fixed(8, 15),
            AllSaints => fixed(11, 1),
            Armistice | UsVeterans => fixed(11, 11),
            UkEarlyMay => nth_weekday(year, 5, Weekday::Monday, 1),
            UkSpringBank => last_weekday(year, 5, Weekday::Monday),
            UkSummerBank => last_weekday(year, 8, Weekday::Monday),
            BoxingDay => fixed(12, 26),
            UsMlk => nth_weekday(year, 1, Weekday::Monday, 3),
            UsPresidents => nth_weekday(year, 2, Weekday::Monday, 3),
            UsMemorial => last_weekday(year, 5, Weekday::Monday),
            UsJuneteenth => fixed(6, 19),
            UsIndependence => fixed(7, 4),
            UsLabor => nth_weekday(year, 9, Weekday::Monday, 1),
            UsColumbus => nth_weekday(year, 10, Weekday::Monday, 2),
            UsThanksgiving => nth_weekday(year, 11, Weekday::Thursday, 4),
            JpComingOfAge => nth_weekday(year, 1, Weekday::Monday, 2),
            JpNationalFoundation => fixed(2, 11),
            JpEmperorsBirthday => fixed(2, 23),
            JpVernalEquinox => fixed(3, equinox_day(year, true)),
            JpShowa => fixed(4, 29),
            JpConstitution => fixed(5, 3),
            JpGreenery => fixed(5, 4),
            JpChildrens => fixed(5, 5),
            JpMarine => nth_weekday(year, 7, Weekday::Monday, 3),
            JpMountain => fixed(8, 11),
            JpRespectForAged => nth_weekday(year, 9, Weekday::Monday, 3),
            JpAutumnalEquinox => fixed(9, equinox_day(year, false)),
            JpSports => nth_weekday(year, 10, Weekday::Monday, 2),
            JpCulture => fixed(11, 3),
            JpLaborThanksgiving => fixed(11, 23),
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

/// Jour du mois de l'équinoxe de `year` (`vernal` = printemps en mars,
/// sinon automne en septembre) — approximation astronomique usuelle utilisée
/// pour 春分の日 / 秋分の日 :
/// `jour = int(C + 0.242194 × (Y − 1980) − int((Y − R) ÷ 4))`, avec C et R
/// dépendant de la période. La division entière est tronquante (sémantique
/// Rust), ce qui correspond à la formule publiée. Précise à ±1 jour sur
/// 1900–2150 ; hors plage, la fourchette la plus proche est utilisée.
fn equinox_day(year: i32, vernal: bool) -> u32 {
    let (c_vernal, c_autumnal, r) = match year {
        1900..=1979 => (20.8357, 23.9588, 1983),
        1980..=2099 => (20.8431, 23.2488, 1980),
        _ => (21.8510, 24.2488, 1980), // 2100–2150, et approximation au-delà
    };
    let c = if vernal { c_vernal } else { c_autumnal };
    let day = (c + 0.242194 * (year - 1980) as f64 - ((year - r) / 4) as f64).trunc();
    debug_assert!(
        (19.0..=24.0).contains(&day),
        "équinoxe {year} hors plage attendue: {day}"
    );
    day as u32
}

/// N-ième `weekday` du mois (`n` ≥ 1).
fn nth_weekday(year: i32, month: u32, wd: Weekday, n: u8) -> Date {
    let first = date::ymd_i32(year, month, 1).expect("premier du mois valide");
    let delta = (wd.number_days_from_monday() as i64
        - first.weekday().number_days_from_monday() as i64)
        .rem_euclid(7);
    first + Duration::days(delta + 7 * (n as i64 - 1))
}

/// Dernier `weekday` du mois.
fn last_weekday(year: i32, month: u32, wd: Weekday) -> Date {
    let (y, m) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let last = date::ymd_i32(y, m, 1).expect("premier du mois suivant valide") - Duration::days(1);
    let delta = (last.weekday().number_days_from_monday() as i64
        - wd.number_days_from_monday() as i64)
        .rem_euclid(7);
    last - Duration::days(delta)
}

/// Les fêtes du pays `country` pour l'année `year`, triées par date.
pub fn holidays_of_year(country: Country, year: i32) -> Vec<(Date, Holiday)> {
    let mut v: Vec<(Date, Holiday)> = ALL
        .iter()
        .filter(|h| h.countries().contains(&country))
        .map(|h| (h.date_in(year), *h))
        .collect();
    v.sort_by_key(|(d, _)| *d);
    v
}

/// La fête du pays `country` tombant le jour `d`, s'il y en a une.
pub fn holiday_on(country: Country, d: Date) -> Option<Holiday> {
    ALL.iter()
        .copied()
        .filter(|h| h.countries().contains(&country))
        .find(|h| h.date_in(d.year()) == d)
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
    fn france_movable_holidays_follow_easter() {
        assert_eq!(Holiday::EasterMonday.date_in(2026), ymd(2026, 4, 6));
        assert_eq!(Holiday::Ascension.date_in(2026), ymd(2026, 5, 14));
        assert_eq!(Holiday::PentecostMonday.date_in(2026), ymd(2026, 5, 25));
        assert_eq!(Holiday::EasterMonday.date_in(2025), ymd(2025, 4, 21));
        assert_eq!(Holiday::Ascension.date_in(2025), ymd(2025, 5, 29));
        assert_eq!(Holiday::PentecostMonday.date_in(2025), ymd(2025, 6, 9));
    }

    #[test]
    fn france_fixed_holidays_are_fixed() {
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
    fn uk_bank_holidays_2026() {
        // Angleterre & Pays de Galles 2026 (dates réelles, sans substitute day).
        assert_eq!(Holiday::GoodFriday.date_in(2026), ymd(2026, 4, 3));
        assert_eq!(Holiday::EasterMonday.date_in(2026), ymd(2026, 4, 6));
        assert_eq!(Holiday::UkEarlyMay.date_in(2026), ymd(2026, 5, 4)); // 1er lundi
        assert_eq!(Holiday::UkSpringBank.date_in(2026), ymd(2026, 5, 25)); // dernier lundi
        assert_eq!(Holiday::UkSummerBank.date_in(2026), ymd(2026, 8, 31)); // dernier lundi d'août
        assert_eq!(Holiday::BoxingDay.date_in(2026), ymd(2026, 12, 26));
        let v = holidays_of_year(Country::Uk, 2026);
        assert_eq!(v.len(), 8, "{v:?}");
    }

    #[test]
    fn us_federal_holidays_2026() {
        assert_eq!(Holiday::UsMlk.date_in(2026), ymd(2026, 1, 19)); // 3e lundi de jan.
        assert_eq!(Holiday::UsPresidents.date_in(2026), ymd(2026, 2, 16)); // 3e lundi de fév.
        assert_eq!(Holiday::UsMemorial.date_in(2026), ymd(2026, 5, 25)); // dernier lundi de mai
        assert_eq!(Holiday::UsJuneteenth.date_in(2026), ymd(2026, 6, 19));
        assert_eq!(Holiday::UsIndependence.date_in(2026), ymd(2026, 7, 4));
        assert_eq!(Holiday::UsLabor.date_in(2026), ymd(2026, 9, 7)); // 1er lundi de sept.
        assert_eq!(Holiday::UsColumbus.date_in(2026), ymd(2026, 10, 12)); // 2e lundi d'oct.
        assert_eq!(Holiday::UsVeterans.date_in(2026), ymd(2026, 11, 11));
        assert_eq!(Holiday::UsThanksgiving.date_in(2026), ymd(2026, 11, 26)); // 4e jeudi de nov.
        let v = holidays_of_year(Country::Us, 2026);
        assert_eq!(v.len(), 11, "{v:?}");
    }

    #[test]
    fn japan_holidays_2026() {
        // Calendrier japonais 2026 (国民の祝日, sans 振替休日 ni 国民の休日).
        assert_eq!(Holiday::NewYear.date_in(2026), ymd(2026, 1, 1));
        assert_eq!(Holiday::JpComingOfAge.date_in(2026), ymd(2026, 1, 12)); // 2e lundi
        assert_eq!(
            Holiday::JpNationalFoundation.date_in(2026),
            ymd(2026, 2, 11)
        );
        assert_eq!(Holiday::JpEmperorsBirthday.date_in(2026), ymd(2026, 2, 23));
        assert_eq!(Holiday::JpVernalEquinox.date_in(2026), ymd(2026, 3, 20));
        assert_eq!(Holiday::JpShowa.date_in(2026), ymd(2026, 4, 29));
        assert_eq!(Holiday::JpConstitution.date_in(2026), ymd(2026, 5, 3));
        assert_eq!(Holiday::JpGreenery.date_in(2026), ymd(2026, 5, 4));
        assert_eq!(Holiday::JpChildrens.date_in(2026), ymd(2026, 5, 5));
        assert_eq!(Holiday::JpMarine.date_in(2026), ymd(2026, 7, 20)); // 3e lundi
        assert_eq!(Holiday::JpMountain.date_in(2026), ymd(2026, 8, 11));
        assert_eq!(Holiday::JpRespectForAged.date_in(2026), ymd(2026, 9, 21)); // 3e lundi
        assert_eq!(Holiday::JpAutumnalEquinox.date_in(2026), ymd(2026, 9, 23));
        assert_eq!(Holiday::JpSports.date_in(2026), ymd(2026, 10, 12)); // 2e lundi
        assert_eq!(Holiday::JpCulture.date_in(2026), ymd(2026, 11, 3));
        assert_eq!(
            Holiday::JpLaborThanksgiving.date_in(2026),
            ymd(2026, 11, 23)
        );
        let v = holidays_of_year(Country::Japan, 2026);
        assert_eq!(v.len(), 16, "{v:?}");
    }

    #[test]
    fn japan_holidays_2025_spot_checks() {
        assert_eq!(Holiday::JpComingOfAge.date_in(2025), ymd(2025, 1, 13));
        assert_eq!(Holiday::JpMarine.date_in(2025), ymd(2025, 7, 21));
        assert_eq!(Holiday::JpRespectForAged.date_in(2025), ymd(2025, 9, 15));
        assert_eq!(Holiday::JpSports.date_in(2025), ymd(2025, 10, 13));
    }

    #[test]
    fn equinoxes_match_known_dates_jst() {
        // Équinoxes réels (heure du Japon) 2022–2028, vérifiés contre les
        // éphémérides : le jour JST peut différer du jour UTC.
        for (year, vernal, autumnal) in [
            (2022, 21, 23),
            (2023, 21, 23),
            (2024, 20, 22),
            (2025, 20, 23),
            (2026, 20, 23),
            (2027, 21, 23),
            (2028, 20, 22),
        ] {
            assert_eq!(
                Holiday::JpVernalEquinox.date_in(year),
                ymd(year, 3, vernal),
                "équinoxe de printemps {year}"
            );
            assert_eq!(
                Holiday::JpAutumnalEquinox.date_in(year),
                ymd(year, 9, autumnal),
                "équinoxe d'automne {year}"
            );
        }
    }

    #[test]
    fn nth_and_last_weekday_edge_cases() {
        // Mois commençant un lundi : delta = 0 (mai 2028 commence un lundi).
        assert_eq!(Holiday::UkEarlyMay.date_in(2028), ymd(2028, 5, 1));
        // Mois finissant un lundi : delta = 0 (août 2026 finit le lundi 31).
        assert_eq!(Holiday::UkSummerBank.date_in(2026), ymd(2026, 8, 31));
        // Février bissextile : dernier lundi de février 2028 = 28 (lun.).
        assert_eq!(last_weekday(2028, 2, Weekday::Monday), ymd(2028, 2, 28));
        // Thanksgiving 2025 : 4e jeudi de novembre = 27.
        assert_eq!(Holiday::UsThanksgiving.date_in(2025), ymd(2025, 11, 27));
    }

    #[test]
    fn country_filtering_and_shared_holidays() {
        // Le 14 juillet n'existe qu'en France ; le 4 juillet qu'aux US.
        assert_eq!(
            holiday_on(Country::France, ymd(2026, 7, 14)),
            Some(Holiday::NationalDay)
        );
        assert_eq!(holiday_on(Country::Us, ymd(2026, 7, 14)), None);
        assert_eq!(
            holiday_on(Country::Us, ymd(2026, 7, 4)),
            Some(Holiday::UsIndependence)
        );
        assert_eq!(holiday_on(Country::France, ymd(2026, 7, 4)), None);
        // Fêtes partagées : NewYear partout (métropole comprise), Christmas
        // FR/UK/US seulement (pas de Noël légal au Japon), EasterMonday FR+UK.
        for c in Country::ALL {
            assert_eq!(holiday_on(c, ymd(2026, 1, 1)), Some(Holiday::NewYear));
        }
        for c in [Country::France, Country::Uk, Country::Us] {
            assert_eq!(holiday_on(c, ymd(2026, 12, 25)), Some(Holiday::Christmas));
        }
        assert_eq!(holiday_on(Country::Japan, ymd(2026, 12, 25)), None);
        // 山の日 (11 août) : Japon uniquement (l'Assomption FR tombe le 15).
        assert_eq!(
            holiday_on(Country::Japan, ymd(2026, 8, 11)),
            Some(Holiday::JpMountain)
        );
        assert_eq!(holiday_on(Country::France, ymd(2026, 8, 11)), None);
        assert_eq!(
            holiday_on(Country::Uk, ymd(2026, 4, 6)),
            Some(Holiday::EasterMonday)
        );
        assert_eq!(holiday_on(Country::Us, ymd(2026, 4, 6)), None);
        // Boxing Day UK uniquement.
        assert_eq!(
            holiday_on(Country::Uk, ymd(2026, 12, 26)),
            Some(Holiday::BoxingDay)
        );
        assert_eq!(holiday_on(Country::France, ymd(2026, 12, 26)), None);
    }

    #[test]
    fn holidays_of_year_sorted_and_complete() {
        let fr = holidays_of_year(Country::France, 2026);
        assert_eq!(fr.len(), 11);
        assert!(fr.windows(2).all(|w| w[0].0 < w[1].0), "tri strict: {fr:?}");
        assert_eq!(fr.first().unwrap().1, Holiday::NewYear);
        assert_eq!(fr.last().unwrap().1, Holiday::Christmas);
        for c in Country::ALL {
            let v = holidays_of_year(c, 2026);
            assert!(v.windows(2).all(|w| w[0].0 < w[1].0), "tri {c:?}: {v:?}");
            assert!(!v.is_empty());
        }
    }

    #[test]
    fn country_meta_roundtrip_and_cycle() {
        assert_eq!(Country::from_meta("fr"), Country::France);
        assert_eq!(Country::from_meta("uk"), Country::Uk);
        assert_eq!(Country::from_meta("us"), Country::Us);
        assert_eq!(Country::from_meta("jp"), Country::Japan);
        assert_eq!(Country::from_meta("xx"), Country::France); // défaut
        assert_eq!(Country::France.as_str(), "fr");
        assert_eq!(Country::Uk.as_str(), "uk");
        assert_eq!(Country::Us.as_str(), "us");
        assert_eq!(Country::Japan.as_str(), "jp");
        assert_eq!(Country::France.next(), Country::Uk);
        assert_eq!(Country::Uk.next(), Country::Us);
        assert_eq!(Country::Us.next(), Country::Japan);
        assert_eq!(Country::Japan.next(), Country::France);
    }

    #[test]
    fn name_keys_are_stable() {
        assert_eq!(Holiday::Christmas.name_key(), "holiday-christmas");
        assert_eq!(Holiday::EasterMonday.name_key(), "holiday-easter-monday");
        assert_eq!(
            Holiday::UsThanksgiving.name_key(),
            "holiday-us-thanksgiving"
        );
        assert_eq!(Holiday::BoxingDay.name_key(), "holiday-boxing-day");
        assert_eq!(
            Holiday::JpVernalEquinox.name_key(),
            "holiday-jp-vernal-equinox"
        );
        assert_eq!(Country::France.name_key(), "country-france");
        assert_eq!(Country::Japan.name_key(), "country-japan");
    }
}
