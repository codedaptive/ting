//! `add_filter`: let a file's names into a namespace through one more filter.

use resolve_dart_directives::NameFilter;
use resolve_dart_directives::Namespace;

/// Add `filter` to the filters through which `file`'s names get into `namespace` (fork `addFilter`,
/// `dart-libraries.ts:624-630`): `EVERY` takes the place of every other, and an equal filter is kept once.
pub(crate) fn add_filter(namespace: &mut Namespace, file: &str, filter: NameFilter) {
    let filters = namespace.entry(file.to_owned()).or_default();
    if filters.first() == Some(&NameFilter::EVERY) {
        return;
    }
    if filter == NameFilter::EVERY {
        *filters = vec![filter];
    } else if !filters.contains(&filter) {
        filters.push(filter);
    }
}
