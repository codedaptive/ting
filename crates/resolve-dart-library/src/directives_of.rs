//! `directives_of`: a Dart file's directives, read once.

use std::sync::Arc;

use resolve_dart_directives::DartDirectives;
use resolve_dart_packages::LibraryCx;
use crate::read_dart_directives::read_dart_directives;

/// The directives at the head of `file`, or `None` when it cannot be read (fork `directivesOf`,
/// `dart-libraries.ts:407-414`). The file is read through the resolver's memo; the answer is kept.
pub(crate) fn directives_of(file: &str, cx: &mut LibraryCx<'_>) -> Option<Arc<DartDirectives>> {
    if let Some(known) = cx.memo.directives.get(file) {
        return known.clone();
    }
    let directives = cx.files.file(cx.ctx, file).map(|source| Arc::new(read_dart_directives(&source.text)));
    cx.memo.directives.insert(file.to_owned(), directives.clone());
    directives
}
