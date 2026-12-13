//! `library_of`: the library a Dart file belongs to.

use crate::directives_of::directives_of;
use resolve_dart_packages::LibraryCx;
use crate::part_parent::part_parent;

/// The library file `file` belongs to: itself, or for a part the library its `part of` chain ends at; `None` when
/// unknown: unreadable, a `part of` naming nothing this finds, or a cycle of parts (fork `libraryOf`,
/// `dart-libraries.ts:584-602`). A part's parent is kept in `parent_of`.
pub(crate) fn library_of(file: &str, cx: &mut LibraryCx<'_>) -> Option<String> {
    if let Some(known) = cx.memo.library_of.get(file) {
        return known.clone();
    }
    // A part cycle ends at `None`.
    cx.memo.library_of.insert(file.to_owned(), None);
    let directives = directives_of(file, cx);
    let library = match directives.as_ref().map(|d| &d.part_of) {
        None => None,
        Some(None) => Some(file.to_owned()),
        Some(Some(part_of)) => part_parent(file, part_of, cx).and_then(|parent| {
            cx.memo.parent_of.insert(file.to_owned(), parent.clone());
            library_of(&parent, cx)
        }),
    };
    cx.memo.library_of.insert(file.to_owned(), library.clone());
    library
}
