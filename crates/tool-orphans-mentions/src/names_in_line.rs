//! `names_in_line`: which of a batch's names a hit line holds (fork orphans.ts `searchOnce`'s `named` regex).

use super::is_ident_char::is_ident_char;

/// The distinct `names` occurring in `line` as whole words, in order of first match. Scans as a regex
/// `(?<!IDENT)(?:a|b|...)(?!IDENT)` matches globally: at each position the first name that fits wins, and the scan
/// resumes after it. `names` must be identifiers (none empty).
pub fn names_in_line<'n>(line: &str, names: &'n [String]) -> Vec<&'n String> {
    let mut found: Vec<&String> = Vec::new();
    let mut at = 0;
    while at < line.len() {
        let rest = &line[at..];
        let after_boundary = !line[..at].chars().next_back().is_some_and(is_ident_char);
        let fits = |name: &&String| {
            rest.strip_prefix(name.as_str()).is_some_and(|tail| !tail.chars().next().is_some_and(is_ident_char))
        };
        match names.iter().find(fits).filter(|_| after_boundary) {
            Some(name) => {
                if !found.contains(&name) {
                    found.push(name);
                }
                at += name.len();
            }
            None => at += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
    found
}
