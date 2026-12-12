use server_core::savings::{savings_line_setting, SAVINGS_ENV};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

pub fn savings_request_env(
    env: &dyn Fn(&str) -> Option<String>,
    home: Option<&Path>,
    err: &mut dyn Write,
) -> BTreeMap<String, String> {
    let mut settings: BTreeMap<_, _> = SAVINGS_ENV
        .into_iter()
        .filter_map(|name| env(name).map(|value| (name.to_owned(), value)))
        .collect();
    if let Some(home) = home {
        settings.insert("HOME".into(), home.to_string_lossy().into_owned());
    }
    savings_line_setting(settings.get("XDG_CONFIG_HOME").map(String::as_str), home, err);
    settings
}
