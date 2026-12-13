//! `exports_of`: the files whose public names a Dart library exports.

use std::collections::HashMap;
use std::sync::Arc;

use crate::add_filter::add_filter;
use resolve_dart_directives::DartNamespaceDirective;
use crate::directives_of::directives_of;
use resolve_dart_packages::LibraryCx;
use crate::library_of::library_of;
use crate::members_of::members_of;
use resolve_dart_directives::NameFilter;
use resolve_dart_directives::Namespace;
use resolve_dart_packages::resolve_dart_uri;

/// The files whose public names `library` exports, each with the filters on the way: its own files, and what its
/// `export`s reach, each export's `show` / `hide` composed with the filters behind it (fork `exportsOf`,
/// `dart-libraries.ts:639-676`). `stack` holds the libraries the walk is inside, by depth. The second value, `low`, is
/// the shallowest of them the walk came back to (`usize::MAX`, the fork's Infinity, for none); a result that leans on
/// one is incomplete until that library finishes, so it is kept only when `low` is no shallower than `library`.
pub(crate) fn exports_of(
    library: &str,
    cx: &mut LibraryCx<'_>,
    stack: &mut HashMap<String, usize>,
) -> (Arc<Namespace>, usize) {
    if let Some(known) = cx.memo.exports.get(library) {
        return (known.clone(), usize::MAX);
    }
    let depth = stack.len();
    stack.insert(library.to_owned(), depth);
    let mut namespace = Namespace::new();
    let mut low = usize::MAX;
    let members = members_of(library, cx);
    for file in members.iter() {
        add_filter(&mut namespace, file, NameFilter::EVERY);
    }
    for file in members.iter() {
        let Some(directives) = directives_of(file, cx) else {
            continue;
        };
        for directive in &directives.exports {
            low = low.min(add_export(&mut namespace, file, directive, cx, stack));
        }
    }
    stack.remove(library);
    let namespace = Arc::new(namespace);
    if low >= depth {
        cx.memo.exports.insert(library.to_owned(), namespace.clone());
    }
    (namespace, low)
}

/// Add to `namespace` what the `export` `directive` in `file` reaches; the shallowest library on `stack` it came
/// back to.
fn add_export(
    namespace: &mut Namespace,
    file: &str,
    directive: &DartNamespaceDirective,
    cx: &mut LibraryCx<'_>,
    stack: &mut HashMap<String, usize>,
) -> usize {
    let mut low = usize::MAX;
    for target in directive.uris.iter().flat_map(|uri| resolve_dart_uri(file, uri, cx)).collect::<Vec<_>>() {
        let Some(exported) = library_of(&target, cx) else {
            continue;
        };
        if let Some(&on_stack) = stack.get(&exported) {
            low = low.min(on_stack);
            continue;
        }
        let (inner, inner_low) = exports_of(&exported, cx, stack);
        low = low.min(inner_low);
        for (declaring, filters) in inner.iter() {
            for filter in filters {
                add_filter(namespace, declaring, directive.filter.then(filter));
            }
        }
    }
    low
}
