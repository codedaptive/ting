//! `php_assigned_property_type`: the type of the variable a PHP property is assigned from.

use resolve_receiver_patterns::normalize_inferred_type_name;
use resolve_receiver_patterns::php_receiver_matcher;
use resolve_receiver_patterns::scannable;
use resolve_base_cache::cached_regex::cached_regex;
use regex::Regex;

/// The type of the variable a classic untyped property is assigned from (fork `inferPhpAssignedPropertyType`,
/// name-matcher.ts:24290-24349): the nearest `$this->prop = $var` at or above the call, else the first below it; then
/// `$var`'s type from the PHP local patterns (`php_receiver_matcher`), read from the assignment's line back up to the
/// first line holding the word `function` (that line itself read first), so another method's `$var` never types it.
/// `escaped` is the property name already regex-escaped; `call` is the call's 0-based line index in `lines`.
pub(crate) fn php_assigned_property_type(escaped: &str, lines: &[String], call: usize) -> Option<String> {
    let assign = cached_regex(&format!(r"\$this->{escaped}(?-u:\b)\s*=\s*\$([A-Za-z0-9_]+)(?-u:\b)"))?;
    let assigned = |(at, line): (usize, &String)| assigned_variable(&assign, line).map(|var| (at, var));
    let (at, var) = lines[..=call]
        .iter()
        .enumerate()
        .rev()
        .find_map(assigned)
        .or_else(|| lines.iter().enumerate().skip(call + 1).find_map(assigned))?;
    let declares = php_receiver_matcher(&var)?;
    let function = cached_regex(r"(?-u:\b)function(?-u:\b)")?;
    for line in lines[..=at].iter().rev() {
        if scannable(line) {
            if let Some(found) = declares(line).iter().find_map(|raw| normalize_inferred_type_name(raw)) {
                return Some(found);
            }
        }
        if function.is_match(line) {
            return None;
        }
    }
    None
}

/// The variable `assign` captures on a line the fork reads (`scannable`).
fn assigned_variable(assign: &Regex, line: &str) -> Option<String> {
    if !scannable(line) {
        return None;
    }
    assign.captures(line).map(|c| c[1].to_string())
}
