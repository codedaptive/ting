//! `scope_of`: what a Dart file's library is made of.

use std::collections::HashSet;
use std::sync::Arc;

use resolve_dart_directives::FileScope;
use resolve_dart_packages::LibraryCx;
use crate::library_of::library_of;
use crate::members_of::members_of;
use resolve_dart_packages::package_of_dir;
use resolve_dart_packages::parent_dir;

/// At most this many files up a part chain lend their imports (fork `dart-libraries.ts:693`).
const IMPORTER_CAP: usize = 32;

/// What `file` can see, or `None` when that is unknown: its library cannot be found, or no pubspec.yaml above it says
/// which package its `package:` imports start from, as for a mason brick's template or a project indexed below its
/// package root (fork `scopeOf`, `dart-libraries.ts:684-701`).
pub(crate) fn scope_of(file: &str, cx: &mut LibraryCx<'_>) -> Option<Arc<FileScope>> {
    if let Some(known) = cx.memo.scopes.get(file) {
        return known.clone();
    }
    let library = package_of_dir(parent_dir(file), cx).and_then(|_| library_of(file, cx));
    let scope = library.map(|library| {
        let mut own: HashSet<String> = members_of(&library, cx).iter().cloned().collect();
        own.insert(file.to_owned());
        let mut importers = Vec::new();
        let mut next = Some(file.to_owned());
        while let Some(current) = next.filter(|_| importers.len() < IMPORTER_CAP) {
            next = if current == library { None } else { cx.memo.parent_of.get(&current).cloned() };
            importers.push(current);
        }
        Arc::new(FileScope { own, importers })
    });
    cx.memo.scopes.insert(file.to_owned(), scope.clone());
    scope
}
