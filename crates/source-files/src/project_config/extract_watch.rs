use crate::liquid::json::{JsonKind, JsonValue};

use super::config_property::config_property;
use super::diagnostic_value_string::diagnostic_value_string;
use super::ProjectWatch;

pub(super) fn extract_watch(parsed: &[JsonValue]) -> ProjectWatch {
    let Some(index) = parsed.last().and_then(|root| config_property(&root.kind, "watch")) else {
        return ProjectWatch::Absent;
    };
    let JsonKind::String(units) = &parsed[index].kind else {
        return ProjectWatch::Other(diagnostic_value_string(parsed, index));
    };
    let value = String::from_utf16_lossy(units);
    match value.as_str() {
        "auto" => ProjectWatch::Auto,
        "filesystem" => ProjectWatch::Filesystem,
        "vcs" => ProjectWatch::Vcs,
        _ => ProjectWatch::Other(value),
    }
}
