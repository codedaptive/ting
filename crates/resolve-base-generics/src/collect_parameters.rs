//! `collect_parameters`: add the parameters a bracket group declares.

use super::declared_parameters::DeclaredParameters;
use super::leading_parameter_name::leading_parameter_name;
use super::matching_bracket::matching_bracket;
use super::split_top_level::split_top_level;
use super::trailing_identifier::trailing_identifier;

/// Add the parameter names of the group opening at `open` in `text`. With `last_word` (a C++ template head) each
/// parameter is the last word before its default, and the default is kept: `int N = 0`, `detail::fixed_string S` and
/// `std::integral T` declare `N`, `S` and `T`.
pub(super) fn collect_parameters(
    text: &str,
    open: usize,
    names: &mut DeclaredParameters,
    last_word: bool,
) {
    let Some(close) = matching_bracket(text, open) else {
        return;
    };
    let angle = text.as_bytes()[open] == b'<';
    for item in split_top_level(&text[open + 1..close], angle) {
        if last_word {
            let equals = item.find('=');
            let declared = trailing_identifier(equals.map_or(item, |at| &item[..at]));
            if let Some(param) = declared.filter(|p| !matches!(*p, "typename" | "class" | "struct"))
            {
                let default = equals.map(|at| item[at + 1..].trim().to_string());
                names.insert(param.to_string(), default);
            }
        } else if let Some(param) = leading_parameter_name(item) {
            if param != "typename" && param != "class" {
                names.entry(param.to_string()).or_insert(None);
            }
        }
    }
}
