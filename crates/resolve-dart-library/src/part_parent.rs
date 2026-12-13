//! `part_parent`: the file a Dart part's `part of` names.

use resolve_dart_directives::DartPartOf;
use crate::directives_of::directives_of;
use resolve_dart_packages::LibraryCx;
use crate::library_files_named::library_files_named;
use resolve_dart_packages::resolve_dart_uri;

/// The file the `part of` of `file` names, or `None` when it names none this can find (fork `partParent`,
/// `dart-libraries.ts:573-581`): by URI, the readable file it resolves to; by library name, the file declaring it.
/// Of several, the one whose `part` directives list `file`, when exactly one does.
pub(crate) fn part_parent(file: &str, part_of: &DartPartOf, cx: &mut LibraryCx<'_>) -> Option<String> {
    let candidates: Vec<String> = match part_of {
        DartPartOf::Uri(uri) => {
            resolve_dart_uri(file, uri, cx).into_iter().filter(|f| directives_of(f, cx).is_some()).collect()
        }
        DartPartOf::Name(name) => library_files_named(name, cx),
    };
    if candidates.len() <= 1 {
        return candidates.into_iter().next();
    }
    let mut listing = candidates.into_iter().filter(|candidate| {
        let parts = directives_of(candidate, cx).map(|d| d.parts.clone()).unwrap_or_default();
        parts.iter().any(|uri| resolve_dart_uri(candidate, uri, cx).iter().any(|part| part == file))
    });
    let first = listing.next();
    if listing.next().is_some() { None } else { first }
}
