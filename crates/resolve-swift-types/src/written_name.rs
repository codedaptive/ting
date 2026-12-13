//! `SwiftTypes::written_name`: a reference as its site writes it.

use std::sync::OnceLock;

use regex::Regex;

use resolve_swift_paths::strip_generic_args;
use crate::swift_types::SwiftTypes;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::types::UnresolvedRef;

/// A qualifier segment: a name, its generic arguments, then a dot.
const SEGMENT: &str = r"[A-Za-z_][A-Za-z0-9_]*(?:<[^<>]*(?:<[^<>]*>[^<>]*)*>)?\s*\.\s*";

/// How far back (or on) the qualifier is looked for.
const REACH: usize = 240;

fn qualifier_before() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(&format!("((?:{SEGMENT})+)$")).expect("the qualifier pattern is a valid regex")
    })
}

/// `qualifier` without generic arguments and spaces, then `name`.
fn clean(qualifier: &str, name: &str) -> String {
    let flat: String = strip_generic_args(qualifier).split_whitespace().collect();
    format!("{flat}{name}")
}

/// `text[from..to]`, with both ends moved inward to character boundaries.
fn slice(text: &str, mut from: usize, mut to: usize) -> &str {
    to = to.min(text.len());
    from = from.min(to);
    while !text.is_char_boundary(from) {
        from += 1;
    }
    while !text.is_char_boundary(to) {
        to -= 1;
    }
    &text[from..to.max(from)]
}

/// Whether `text` has `name` at byte `column`.
fn has_name_at(text: &str, column: usize, name: &str) -> bool {
    text.get(column..)
        .is_some_and(|rest| rest.starts_with(name))
}

/// A line that begins with `&` and a blank (a composition's continuation line).
fn starts_with_ampersand(text: &str) -> bool {
    let rest = text.trim_start_matches([' ', '\t']);
    rest.strip_prefix('&')
        .is_some_and(|after| after.starts_with([' ', '\t']))
}

impl SwiftTypes<'_> {
    /// The reference as its site writes it. The index keeps a Swift type annotation or construction by its last
    /// segment (`Build.Id` is a ref named `Id`), so whether the name was qualified is read back from the line: a type
    /// annotation's column is the name's (`Build.|Id`), a construction's is the chain's
    /// (`|API.PackageController.GetRoute.Model(`). Never called for an inheritance entry, whose ref already carries its
    /// dotted path.
    pub fn written_name(&self, r: &UnresolvedRef) -> String {
        let name = &r.reference_name;
        if name.contains('.') {
            return name.clone();
        }
        let Some(lines) = self.lines_of(&r.file_path) else {
            return name.clone();
        };
        let Some(text) = lines
            .get((r.line as usize).wrapping_sub(1))
            .filter(|t| !t.is_empty())
        else {
            return name.clone();
        };
        let at = r.column as usize;
        // A composition's `&` line is parsed one column left of the file, its `&` moved onto the line before.
        let continued = !has_name_at(text, at, name)
            && starts_with_ampersand(text)
            && has_name_at(text, at + 1, name);
        let column = if continued { at + 1 } else { at };
        if has_name_at(text, column, name) {
            return qualifier_before()
                .captures(slice(text, column.saturating_sub(REACH), column))
                .map_or_else(|| name.clone(), |c| clean(&c[1], name));
        }
        let pattern = format!(r"^((?:{SEGMENT})+){}(?-u:\b)", regex::escape(name));
        cached_regex(&pattern)
            .and_then(|re| {
                re.captures(slice(text, at, at + REACH))
                    .map(|c| clean(&c[1], name))
            })
            .unwrap_or_else(|| name.clone())
    }
}
