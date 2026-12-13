//! `collect_cpp_templates`: the type parameters of a C++ `template <...>` head above a declaration.

use std::sync::OnceLock;

use regex::Regex;

use super::collect_parameters::collect_parameters;
use super::declared_parameters::DeclaredParameters;

/// The parameters of every `template <...>` in the lines just above a declaration (its own line and the two before).
pub(super) fn collect_cpp_templates(
    lines: &[String],
    start_line: u32,
    names: &mut DeclaredParameters,
) {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    let pattern = PATTERN.get_or_init(|| {
        Regex::new(r"\btemplate\s*<").expect("the template pattern is a valid regex")
    });
    let to = (start_line as usize).min(lines.len());
    let from = (start_line as usize).saturating_sub(3).min(to);
    let above = lines[from..to].join("\n");
    for found in pattern.find_iter(&above) {
        collect_parameters(&above, found.end() - 1, names, true);
    }
}
