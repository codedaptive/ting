//! `NameFilter::new`.

use std::collections::BTreeSet;

use crate::name_filter::NameFilter;

impl NameFilter {
    /// The filter of a `show` list and a `hide` list (fork `makeFilter`, `dart-libraries.ts:40-44`): an empty `hide`
    /// hides nothing, so with no `show` the filter is `EVERY`. An empty `show` lets no name through.
    pub fn new(show: Option<BTreeSet<String>>, hide: Option<BTreeSet<String>>) -> Self {
        Self { show, hide: hide.filter(|hidden| !hidden.is_empty()) }
    }
}
