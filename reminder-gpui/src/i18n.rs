//! The strings the break overlay needs, read from the app's own locale files.

use serde_json::Value;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

pub struct I18n {
    chain: Vec<Value>,
}

impl I18n {
    /// Falls back from the exact locale to its base language, then English.
    pub fn new(language: &str) -> Self {
        let base = language.split('-').next().unwrap_or("en");
        let chain = [language, base, "en"]
            .iter()
            .filter_map(|code| LOCALES.iter().find(|(name, _)| name == code))
            .filter_map(|(_, json)| serde_json::from_str(json).ok())
            .collect();
        Self { chain }
    }

    pub fn t(&self, key: &str) -> String {
        self.chain
            .iter()
            .find_map(|root| {
                key.split('.')
                    .try_fold(root, |value, part| value.get(part))
                    .and_then(Value::as_str)
            })
            .unwrap_or(key)
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_back_and_reads_nested_keys() {
        assert_eq!(I18n::new("xx-YY").t("reminderOverlay.skipThisTime"), "Skip this Time");
        assert_ne!(I18n::new("bn").t("common.todayTasks"), "common.todayTasks");
    }
}
