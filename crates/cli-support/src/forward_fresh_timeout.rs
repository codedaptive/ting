use std::collections::BTreeMap;

pub(super) fn forward_fresh_timeout(
    env: &dyn Fn(&str) -> Option<String>,
    settings: &mut BTreeMap<String, String>,
) {
    const KEY: &str = "CCTING_FRESH_TIMEOUT_MS";
    if let Some(value) = env(KEY) {
        settings.insert(KEY.to_owned(), value);
    }
}
