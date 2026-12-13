//! `scala_package_clauses`: a Scala file's `package` clauses.

use std::sync::LazyLock;

use regex::Regex;

/// A line that is one `package a.b` clause (fork `name-matcher.ts:7694, 7887`).
static PACKAGE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*package\s+([0-9A-Za-z_.]+)\s*$").ok());

/// The dotted names of `source`'s `package` clause lines, in order: `package sttp.client4` gives `sttp.client4`. A
/// `package object` line is no clause.
pub(crate) fn scala_package_clauses(source: &str) -> Vec<&str> {
    PACKAGE.as_ref().map_or_else(Vec::new, |re| {
        re.captures_iter(source)
            .filter_map(|c| c.get(1))
            .map(|m| m.as_str())
            .collect()
    })
}
