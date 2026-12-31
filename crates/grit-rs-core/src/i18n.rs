//! Internationalisation (i18n) via Mozilla Fluent, embedded in the binary.
//!
//! Language resolution order: explicit `--lang` / `GRIT_LANG`, then the
//! environment (`LC_ALL` > `LC_MESSAGES` > `LANG`), else `en`. `en` is always
//! loaded as the fallback resource: within one bundle the first added
//! resource wins per key, so the negotiated locale's resource is added
//! first and `en` last. Unknown locales (e.g. `es`) fall back to `en`.
//!
//! The bundle lives in a thread-local (the app is single-threaded; each test
//! thread gets its own bundle, initialized lazily from the environment or
//! explicitly with [`init`]).

use std::cell::RefCell;

use fluent_bundle::{FluentBundle, FluentResource};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::{FluentArgs, FluentValue};

const EN_FTL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/en.ftl"));
const FR_FTL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/fr.ftl"));
const JA_FTL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/ja.ftl"));

/// Locales shipped in the binary.
pub const AVAILABLE: &[&str] = &["en", "fr", "ja"];
/// Fallback locale, always loaded last.
pub const DEFAULT_LOCALE: &str = "en";

thread_local! {
    static BUNDLE: RefCell<Option<FluentBundle<FluentResource>>> = const { RefCell::new(None) };
}

fn resource_for(lang: &LanguageIdentifier) -> Option<FluentResource> {
    let src = match lang.language.as_str() {
        "en" => EN_FTL,
        "fr" => FR_FTL,
        "ja" => JA_FTL,
        _ => return None,
    };
    FluentResource::try_new(src.to_string()).ok()
}

fn available_langids() -> Vec<LanguageIdentifier> {
    AVAILABLE.iter().filter_map(|s| s.parse().ok()).collect()
}

/// Locales requested by the environment: first set of LC_ALL / LC_MESSAGES /
/// LANG wins (`C`, `POSIX`, `C.UTF-8`… and empty values are ignored).
fn requested_from_env() -> Vec<LanguageIdentifier> {
    let vars = [
        ("LC_ALL", std::env::var("LC_ALL").ok()),
        ("LC_MESSAGES", std::env::var("LC_MESSAGES").ok()),
        ("LANG", std::env::var("LANG").ok()),
    ];
    requested_from(vars)
}

fn requested_from(vars: [(&str, Option<String>); 3]) -> Vec<LanguageIdentifier> {
    for (_, val) in vars {
        let Some(v) = val else { continue };
        let v = v.trim();
        // "C", "POSIX", "C.UTF-8"… are not locales: keep looking
        if v.is_empty() || v == "POSIX" || v == "C" || v.starts_with("C.") {
            continue;
        }
        // env values look like "fr_FR.UTF-8": drop the codeset, underscores -> hyphens
        return v
            .split(',')
            .filter_map(|l| {
                let l = l.trim().split('.').next().unwrap_or(l).replace('_', "-");
                l.parse().ok()
            })
            .collect();
    }
    Vec::new()
}

fn build_bundle(requested: &[LanguageIdentifier]) -> FluentBundle<FluentResource> {
    let available = available_langids();
    let default: LanguageIdentifier = DEFAULT_LOCALE
        .parse()
        .expect("DEFAULT_LOCALE is a valid langid");
    let negotiated = negotiate_languages(
        requested,
        &available,
        Some(&default),
        NegotiationStrategy::Filtering,
    );
    let mut bundle = FluentBundle::new(negotiated.iter().map(|l| (*l).clone()).collect());
    // add_resource keeps the first resource for a key: locale first, en last.
    for l in &negotiated {
        if let Some(res) = resource_for(l) {
            let _ = bundle.add_resource(res);
        }
    }
    if !negotiated.contains(&&default)
        && let Some(res) = resource_for(&default)
    {
        let _ = bundle.add_resource(res);
    }
    // no bidi isolating marks around interpolations in terminal output
    bundle.set_use_isolating(false);
    bundle
}

/// Initializes the bundle for this thread. `lang` is the explicit override
/// (`--lang` / `GRIT_LANG`); when `None`, the environment is used.
pub fn init(lang: Option<&str>) {
    let requested: Vec<LanguageIdentifier> = match lang.map(str::trim) {
        Some(l) if !l.is_empty() => vec![l.parse().unwrap_or_else(|_| {
            DEFAULT_LOCALE
                .parse()
                .expect("DEFAULT_LOCALE is a valid langid")
        })],
        _ => requested_from_env(),
    };
    let bundle = build_bundle(&requested);
    BUNDLE.with(|b| *b.borrow_mut() = Some(bundle));
}

/// The bundle's primary locale (e.g. `"fr"`), for diagnostics/tests.
pub fn current_locale() -> String {
    with_bundle(|b| {
        b.locales
            .first()
            .map(|l| l.to_string())
            .unwrap_or_else(|| DEFAULT_LOCALE.to_string())
    })
}

fn with_bundle<R>(f: impl FnOnce(&FluentBundle<FluentResource>) -> R) -> R {
    BUNDLE.with(|cell| {
        let mut b = cell.borrow_mut();
        if b.is_none() {
            *b = Some(build_bundle(&requested_from_env()));
        }
        f(b.as_ref().expect("fluent bundle is Some after load"))
    })
}

fn t_with(key: &str, args: Option<&FluentArgs>) -> String {
    with_bundle(|b| {
        let Some(msg) = b.get_message(key) else {
            return key.to_string();
        };
        let Some(pattern) = msg.value() else {
            return key.to_string();
        };
        let mut errors = Vec::new();
        b.format_pattern(pattern, args, &mut errors).into_owned()
    })
}

/// Translates `key` (no arguments). Unknown keys are returned as-is.
pub fn t(key: &str) -> String {
    t_with(key, None)
}

/// Translates `key` with string arguments.
pub fn t_args(key: &str, args: &[(&str, String)]) -> String {
    let mut fa = FluentArgs::new();
    for (k, v) in args {
        fa.set(*k, FluentValue::from(v.clone()));
    }
    t_with(key, Some(&fa))
}

/// Translates `key` with a prepared [`FluentArgs`].
pub fn t_with_args(key: &str, args: &FluentArgs) -> String {
    t_with(key, Some(args))
}

/// Localized status name (used in `stat` output).
pub fn status_name(s: crate::model::Status) -> String {
    match s {
        crate::model::Status::Completed => t("status-completed"),
        crate::model::Status::InProgress => t("status-in-progress"),
        crate::model::Status::Inactive => t("status-inactive"),
        // `Status` is `#[non_exhaustive]` in mirt-core 0.6
        _ => t("status-inactive"),
    }
}

/// `t!("key")` or `t!("key", "arg" => value, ...)` — values convert into
/// [`FluentValue`] (strings, numbers for plural selectors, …).
#[macro_export]
macro_rules! t {
    ($key:literal) => { $crate::i18n::t($key) };
    ($key:literal, $($name:literal => $val:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::FluentArgs::new();
        $( args.set($name, $crate::i18n::FluentValue::from($val)); )+
        $crate::i18n::t_with_args($key, &args)
    }};
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn french_bundle() {
        init(Some("fr"));
        assert_eq!(current_locale(), "fr");
        assert_eq!(t("err-node-not-found"), "nœud inexistant");
        assert_eq!(
            t!("err-reserved-name", "name" => "2020-11-10"),
            "2020-11-10 est un nom réservé"
        );
        assert_eq!(t("month-2"), "février");
        assert_eq!(t("day-0"), "lu");
    }

    #[test]
    fn english_bundle() {
        init(Some("en"));
        assert_eq!(current_locale(), "en");
        assert_eq!(t("err-node-not-found"), "node does not exist");
        assert_eq!(t("month-2"), "February");
        assert_eq!(t("day-0"), "Mo");
    }

    #[test]
    fn japanese_bundle() {
        init(Some("ja"));
        assert_eq!(current_locale(), "ja");
        assert_eq!(t("err-node-not-found"), "ノードが存在しません");
        assert_eq!(t("month-2"), "2月");
        assert_eq!(t("day-0"), "月");
        assert_eq!(t("status-completed"), "完了");
        // variante régionale : ja-JP négocie vers ja
        init(Some("ja-JP"));
        assert_eq!(current_locale(), "ja");
        assert_eq!(t("err-node-not-found"), "ノードが存在しません");
    }

    #[test]
    fn unknown_locale_falls_back_to_en() {
        init(Some("es"));
        assert_eq!(t("err-node-not-found"), "node does not exist");
    }

    #[test]
    fn regional_variant_negotiates_to_base_language() {
        init(Some("fr-FR"));
        assert_eq!(t("err-node-not-found"), "nœud inexistant");
        init(Some("en-US"));
        assert_eq!(t("err-node-not-found"), "node does not exist");
    }

    #[test]
    fn plural_selectors_use_numbers() {
        init(Some("en"));
        assert_eq!(
            t!("cli-imported", "trees" => 1usize, "nodes" => 2usize),
            "Imported 1 tree (2 nodes)"
        );
        assert_eq!(
            t!("cli-imported", "trees" => 3usize, "nodes" => 1usize),
            "Imported 3 trees (1 node)"
        );
        init(Some("fr"));
        assert_eq!(
            t!("cli-imported", "trees" => 1usize, "nodes" => 1usize),
            "1 arbre importé (1 nœud)"
        );
        assert_eq!(
            t!("cli-imported", "trees" => 2usize, "nodes" => 5usize),
            "2 arbres importés (5 nœuds)"
        );
    }

    #[test]
    fn missing_key_returns_the_key() {
        init(Some("en"));
        assert_eq!(t("no-such-key"), "no-such-key");
    }

    #[test]
    fn env_detection_order_and_c_locales() {
        let fr = || Some("fr_FR.UTF-8".to_string());
        let en = || Some("en_US.UTF-8".to_string());
        // LC_ALL wins over LC_MESSAGES/LANG
        let r = requested_from([("LC_ALL", fr()), ("LC_MESSAGES", en()), ("LANG", en())]);
        assert_eq!(r[0].to_string(), "fr-FR");
        // C / C.UTF-8 / POSIX are skipped, LANG is used
        let r = requested_from([
            ("LC_ALL", Some("C.UTF-8".to_string())),
            ("LC_MESSAGES", Some("C".to_string())),
            ("LANG", fr()),
        ]);
        assert_eq!(r[0].to_string(), "fr-FR");
        // nothing set -> empty (default en applied later)
        let r = requested_from([("LC_ALL", None), ("LC_MESSAGES", None), ("LANG", None)]);
        assert!(r.is_empty());
        let r = requested_from([
            ("LC_ALL", Some("POSIX".to_string())),
            ("LC_MESSAGES", None),
            ("LANG", Some("".to_string())),
        ]);
        assert!(r.is_empty());
    }

    /// Clés d'un fichier .ftl (lignes `clé = valeur`, hors commentaires).
    fn ftl_keys(src: &str) -> Vec<String> {
        src.lines()
            .filter_map(|line| {
                let line = line.trim_end();
                if line.starts_with('#') || !line.contains(" =") {
                    return None;
                }
                Some(line.split(" =").next().unwrap().trim().to_string())
            })
            .collect()
    }

    #[test]
    fn all_locales_have_the_same_keys() {
        let en = ftl_keys(EN_FTL);
        for (name, src) in [("fr", FR_FTL), ("ja", JA_FTL)] {
            let other = ftl_keys(src);
            for key in &en {
                assert!(other.contains(key), "clé manquante dans {name}.ftl: {key}");
            }
            for key in &other {
                assert!(en.contains(key), "clé en trop dans {name}.ftl: {key}");
            }
        }
    }
}
