//! `NameFilter`: the names an import's or export's `show` / `hide` combinators let through.

use std::collections::BTreeSet;

/// The names a Dart `show` / `hide` combinator chain lets through (fork `NameFilter`, `dart-libraries.ts:31-36`):
/// `show` `None` lets every name through, `hide` `None` hides none. The sets are ordered, so two filters that let the
/// same names through compare equal, which is what the fork's `key` is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameFilter {
    pub show: Option<BTreeSet<String>>,
    pub hide: Option<BTreeSet<String>>,
}

impl NameFilter {
    /// Every name gets through (fork `EVERY_NAME`, `dart-libraries.ts:38`).
    pub const EVERY: Self = Self { show: None, hide: None };
}
