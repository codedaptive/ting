//! `like_candidates`: the fork's `searchNodesLike` (queries.ts:2224-2300), over the node catalog.

use super::candidate::Candidate;
use super::candidate::CandidateFilters;
use super::node_catalog::NodeCatalog;

/// The substring search that runs when FTS finds nothing (camelCase parts: `signIn` finds `signInWithGoogle`).
///
/// First the fork's gate: a `text` of ASCII letters and digits only that is inside no lowercased distinct name and
/// no lowercased `[a-z0-9]` run of a qualified name can match nothing, so the answer is empty without a scan. Then
/// every node whose name or qualified name is `LIKE '%text%'` (or whose name is `LIKE 'text%'`), graded as the
/// fork's `CASE`: 1.0 when the name equals `text` (case-sensitive), 0.9 when it starts with it, 0.8 when it holds it,
/// 0.7 when only the qualified name does. LIKE folds ASCII case only and reads `%` and `_` in `text` as wildcards
/// (`sqlite_like`). Ordered by grade, then by the name's length in characters (SQLite's `length`), then row order;
/// `filters` apply before `offset` and `limit`.
pub fn like_candidates(
    catalog: &NodeCatalog,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
) -> Vec<Candidate> {
    if like_gate_rejects(catalog, text) {
        return Vec::new();
    }
    let starts_with = format!("{text}%");
    let contains = format!("%{text}%");
    let mut graded: Vec<(f64, usize, usize)> = Vec::new();
    for (at, row) in catalog.rows.iter().enumerate() {
        let name_contains = sqlite_like(&contains, &row.name);
        let qualified_contains = sqlite_like(&contains, &row.qualified_name);
        let name_starts = sqlite_like(&starts_with, &row.name);
        if !(name_contains || qualified_contains || name_starts) {
            continue;
        }
        if !filters.admits(row.kind, row.language, &row.name, &row.file_path) {
            continue;
        }
        let grade = if row.name == text {
            1.0
        } else if name_starts {
            0.9
        } else if name_contains {
            0.8
        } else {
            // A qualified-name match: the fork's `ELSE 0.5` is unreachable, since a row passing the WHERE matches
            // one of the arms above.
            0.7
        };
        graded.push((grade, row.name.chars().count(), at));
    }
    graded.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    graded
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(score, _, at)| Candidate {
            id: catalog.rows[at].id.clone(),
            score,
        })
        .collect()
}

/// Only an ASCII alphanumeric word absent from both name lists is ruled out without SQL.
pub fn like_gate_rejects(catalog: &NodeCatalog, text: &str) -> bool {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return false;
    }
    let word = text.to_ascii_lowercase();
    !catalog.lowered_names_joined.contains(&word) && !catalog.qualified_runs_joined.contains(&word)
}

/// Whether `text` matches `pattern` as SQLite's built-in LIKE decides (sqlite3.c `patternCompare`, the default
/// `case_sensitive_like = OFF`): `%` matches any run of characters, empty included, `_` exactly one character, and
/// every other character itself, ignoring case for ASCII letters only (`é` never matches `É`). Characters are code
/// points, as SQLite reads UTF-8. There is no escape: the fork passes the query in as it is, so a `%` or `_` the
/// user typed is a wildcard.
pub(super) fn sqlite_like(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    // The last `%` seen and the text position it is being tried at: on a mismatch the `%` takes one more character.
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        if p < pattern.len() && pattern[p] == '%' {
            star = Some((p, t));
            p += 1;
        } else if p < pattern.len() && (pattern[p] == '_' || same(pattern[p], text[t])) {
            p += 1;
            t += 1;
        } else if let Some((star_p, star_t)) = star {
            p = star_p + 1;
            t = star_t + 1;
            star = Some((star_p, star_t + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|&c| c == '%')
}

/// SQLite's LIKE character test: equal, or both ASCII and equal once lowercased.
fn same(a: char, b: char) -> bool {
    a == b || (a.is_ascii() && b.is_ascii() && a.eq_ignore_ascii_case(&b))
}
