//! `imported_filters`: through which filters a file's imports bring a declaring file's names in.

use std::collections::HashMap;
use std::sync::Arc;

use crate::add_filter::add_filter;
use crate::directives_of::directives_of;
use crate::exports_of::exports_of;
use resolve_dart_directives::FileScope;
use resolve_dart_packages::LibraryCx;
use crate::library_of::library_of;
use resolve_dart_directives::NameFilter;
use resolve_dart_directives::Namespace;
use resolve_dart_packages::resolve_dart_uri;

/// The filters through which the imports of `file` (whose scope is `scope`) written with `prefix` (empty for none)
/// bring `decl_file`'s names in: empty when they bring in none of them, `None` when no import has that prefix (fork
/// `importedFilters`, `dart-libraries.ts:708-739`). Each import's filter is composed with the filters of what the
/// imported library exports. Kept per file, prefix and declaring file.
pub(crate) fn imported_filters(
    file: &str,
    scope: &FileScope,
    prefix: &str,
    decl_file: &str,
    cx: &mut LibraryCx<'_>,
) -> Option<Vec<NameFilter>> {
    let imported = imports_by_prefix(file, scope, cx);
    let Some(libraries) = imported.get(prefix) else {
        return prefix.is_empty().then(Vec::new);
    };
    let key = (file.to_owned(), prefix.to_owned(), decl_file.to_owned());
    if let Some(known) = cx.memo.visible.get(&key) {
        return Some(known.clone());
    }
    let mut through = Namespace::new();
    for (filter, library) in libraries {
        let (exported, _) = exports_of(library, cx, &mut HashMap::new());
        for inner in exported.get(decl_file).into_iter().flatten() {
            add_filter(&mut through, decl_file, filter.then(inner));
        }
    }
    let filters = through.remove(decl_file).unwrap_or_default();
    cx.memo.visible.insert(key, filters.clone());
    Some(filters)
}

/// By import prefix (empty for none), the libraries the imports of `scope`'s importers name, each with its import's
/// filter; read on first use for `file` (fork `dart-libraries.ts:709-724`).
fn imports_by_prefix(
    file: &str,
    scope: &FileScope,
    cx: &mut LibraryCx<'_>,
) -> Arc<HashMap<String, Vec<(NameFilter, String)>>> {
    if let Some(known) = cx.memo.imported.get(file) {
        return known.clone();
    }
    let mut imported: HashMap<String, Vec<(NameFilter, String)>> = HashMap::new();
    for importer in &scope.importers {
        let Some(directives) = directives_of(importer, cx) else {
            continue;
        };
        for directive in &directives.imports {
            let libraries = imported.entry(directive.prefix.clone().unwrap_or_default()).or_default();
            for target in directive.uris.iter().flat_map(|uri| resolve_dart_uri(importer, uri, cx)).collect::<Vec<_>>() {
                if let Some(library) = library_of(&target, cx) {
                    libraries.push((directive.filter.clone(), library));
                }
            }
        }
    }
    let imported = Arc::new(imported);
    cx.memo.imported.insert(file.to_owned(), imported.clone());
    imported
}
