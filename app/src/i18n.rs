use icu_decimal::{
    DecimalFormatter,
    input::{Decimal, FloatPrecision},
};
use icu_experimental::displaynames::{DisplayNamesOptions, LanguageDisplay, multi::LocaleDisplayNamesFormatter};
use icu_list::{ListFormatter, options::ListFormatterOptions};
use icu_locale::Locale;
use icu_plurals::{PluralCategory, PluralRules};
use serde_json::Value;
use std::collections::BTreeMap;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

pub const BASE_LANGUAGE: &str = "es";
const DEFAULT_NAMESPACE: &str = "common";
const FORMAT_NAMESPACE: &str = "format";
const COUNT: &str = "count";
const SECONDS_PER_MINUTE: u32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Percent,
    Gigabytes,
    Megabytes,
    Speed,
    Gigahertz,
}

impl Unit {
    const ALL: [Unit; 5] = [Unit::Percent, Unit::Gigabytes, Unit::Megabytes, Unit::Speed, Unit::Gigahertz];

    fn key(self) -> &'static str {
        match self {
            Unit::Percent => "percent",
            Unit::Gigabytes => "gigabytes",
            Unit::Megabytes => "megabytes",
            Unit::Speed => "speed",
            Unit::Gigahertz => "gigahertz",
        }
    }

    fn digits(self) -> i16 {
        match self {
            Unit::Percent => 0,
            Unit::Gigahertz => 2,
            Unit::Gigabytes | Unit::Megabytes | Unit::Speed => 1,
        }
    }

    pub fn named(key: &str) -> Option<Unit> {
        Unit::ALL.into_iter().find(|unit| unit.key() == key)
    }
}

/// Everything OfficeGo needs to speak one language: its texts and its number, list and plural rules.
struct Language {
    texts: BTreeMap<String, Value>,
    plurals: PluralRules,
    decimals: DecimalFormatter,
    lists: ListFormatter,
    names: LocaleDisplayNamesFormatter,
}

impl Language {
    fn new(code: &str, texts: BTreeMap<String, Value>) -> Language {
        let locale: Locale = code.parse().expect("locale folders are named by language code");
        let mut naming = DisplayNamesOptions::default();
        naming.language_display = LanguageDisplay::Standard;
        Language {
            texts,
            plurals: PluralRules::try_new_cardinal((&locale).into()).expect("compiled plural rules"),
            decimals: DecimalFormatter::try_new((&locale).into(), Default::default()).expect("compiled decimal data"),
            lists: ListFormatter::try_new_and((&locale).into(), ListFormatterOptions::default()).expect("compiled list data"),
            names: LocaleDisplayNamesFormatter::try_new((&locale).into(), naming).expect("compiled display names"),
        }
    }

    fn text(&self, namespace: &str, path: &str) -> Option<&str> {
        path.split('.').try_fold(self.texts.get(namespace)?, |node, part| node.get(part))?.as_str()
    }

    fn plural(&self, namespace: &str, path: &str, count: Option<f64>) -> Option<&str> {
        count.and_then(|count| self.text(namespace, &format!("{path}_{}", self.suffix(count)))).or_else(|| self.text(namespace, path))
    }

    fn suffix(&self, count: f64) -> &'static str {
        match self.plurals.category_for(&Decimal::try_from_f64(count, FloatPrecision::RoundTrip).unwrap_or_default()) {
            PluralCategory::Zero => "zero",
            PluralCategory::One => "one",
            PluralCategory::Two => "two",
            PluralCategory::Few => "few",
            PluralCategory::Many => "many",
            PluralCategory::Other => "other",
        }
    }
}

pub struct Texts {
    languages: BTreeMap<String, Language>,
}

fn interpolate(template: &str, args: &[(&str, String)]) -> String {
    args.iter().fold(template.to_string(), |text, (name, value)| text.replace(&format!("{{{{{name}}}}}"), value))
}

impl Texts {
    pub fn load() -> Texts {
        let mut grouped: BTreeMap<&str, BTreeMap<String, Value>> = BTreeMap::new();
        for (language, namespace, content) in LOCALES {
            let parsed = serde_json::from_str(content).unwrap_or_else(|error| panic!("{language}/{namespace}.json: {error}"));
            grouped.entry(language).or_default().insert(namespace.to_string(), parsed);
        }
        Texts { languages: grouped.into_iter().map(|(code, texts)| (code.to_string(), Language::new(code, texts))).collect() }
    }

    pub fn codes(&self) -> impl Iterator<Item = &str> {
        self.languages.keys().map(String::as_str)
    }

    /// The first of the system's preferred languages OfficeGo speaks, or the base one.
    pub fn pick(&self, preferred: &[String]) -> String {
        preferred
            .iter()
            .filter_map(|tag| tag.split(['-', '_']).next())
            .map(str::to_lowercase)
            .find(|code| self.languages.contains_key(code))
            .unwrap_or_else(|| BASE_LANGUAGE.to_string())
    }

    fn language(&self, code: &str) -> &Language {
        self.languages.get(code).or_else(|| self.languages.get(BASE_LANGUAGE)).expect("the base language ships")
    }

    /// An i18next key with its `{{values}}` filled and its plural picked by `count`.
    pub fn translate(&self, code: &str, key: &str, args: &[(&str, String)]) -> String {
        let (namespace, path) = key.split_once(':').unwrap_or((DEFAULT_NAMESPACE, key));
        let count = args.iter().find(|(name, _)| *name == COUNT).and_then(|(_, value)| value.parse::<f64>().ok());
        let found = self.language(code).plural(namespace, path, count).or_else(|| self.language(BASE_LANGUAGE).plural(namespace, path, count));
        found.map_or_else(|| key.to_string(), |template| interpolate(template, args))
    }

    pub fn number(&self, code: &str, value: f64, digits: i16) -> String {
        let mut decimal = Decimal::try_from_f64(value, FloatPrecision::RoundTrip).unwrap_or_default();
        decimal.round(-digits);
        decimal.absolute.pad_end(-digits);
        self.language(code).decimals.format_to_string(&decimal)
    }

    fn compact(&self, code: &str, value: f64, digits: i16) -> String {
        let mut decimal = Decimal::try_from_f64(value, FloatPrecision::RoundTrip).unwrap_or_default();
        decimal.round(-digits);
        decimal.absolute.trim_end();
        self.language(code).decimals.format_to_string(&decimal)
    }

    /// A value with its unit the way the language writes it, like «1,5 GB».
    pub fn unit(&self, code: &str, unit: Unit, value: f64) -> String {
        self.translate(code, &format!("{FORMAT_NAMESPACE}:{}", unit.key()), &[("value", self.compact(code, value, unit.digits()))])
    }

    /// A length of time as minutes and seconds, like 18:43.
    pub fn clock(seconds: u32) -> String {
        format!("{}:{:02}", seconds / SECONDS_PER_MINUTE, seconds % SECONDS_PER_MINUTE)
    }

    /// Items joined the way the language does, like «Word, Excel y PowerPoint».
    pub fn list(&self, code: &str, items: &[String]) -> String {
        self.language(code).lists.format_to_string(items.iter())
    }

    /// An Office language code in words, like «español (México)» for es-mx.
    pub fn office_language(&self, code: &str, office: &str) -> String {
        office.parse::<Locale>().map_or_else(|_| office.to_string(), |locale| self.language(code).names.of(&locale).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(pairs: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
        pairs.iter().map(|(name, value)| (*name, value.to_string())).collect()
    }

    #[test]
    fn every_language_speaks_the_base_keys() {
        let texts = Texts::load();
        assert!(texts.codes().count() >= 2);
        assert_eq!(texts.translate("en", "common:cancel", &[]), "Cancel");
        assert_eq!(texts.translate("es", "cancel", &[]), "Cancelar");
        assert_eq!(texts.translate("xx", "common:cancel", &[]), "Cancelar");
        assert_eq!(texts.translate("es", "common:missing", &[]), "common:missing");
    }

    #[test]
    fn plurals_follow_the_language_rules() {
        let texts = Texts::load();
        let one = texts.translate("en", "install:appsNote", &values(&[("count", "1"), ("size", "4 GB")]));
        let many = texts.translate("en", "install:appsNote", &values(&[("count", "3"), ("size", "4 GB")]));
        assert_ne!(one, many);
        assert!(many.contains('3') && many.contains("4 GB"), "{many}");
    }

    #[test]
    fn numbers_lists_and_names_follow_the_language() {
        let texts = Texts::load();
        assert_eq!(texts.unit("es", Unit::Gigabytes, 1.54), "1,5 GB");
        assert_eq!(texts.unit("en", Unit::Gigabytes, 1.54), "1.5 GB");
        assert_eq!(texts.unit("en", Unit::Gigabytes, 2.0), "2 GB");
        assert_eq!(texts.unit("es", Unit::Percent, 45.4), "45\u{a0}%");
        assert_eq!(texts.number("en", 3.0, 1), "3.0");
        assert_eq!(Texts::clock(1123), "18:43");
        let apps = ["Word", "Excel", "PowerPoint"].map(String::from);
        assert_eq!(texts.list("es", &apps), "Word, Excel y PowerPoint");
        assert_eq!(texts.list("en", &apps), "Word, Excel, and PowerPoint");
        assert_eq!(texts.office_language("es", "es-mx"), "español (México)");
        assert_eq!(texts.pick(&["en-US".to_string()]), "en");
        assert_eq!(texts.pick(&["de-DE".to_string()]), "es");
    }
}
