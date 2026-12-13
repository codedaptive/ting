//! `library_files_named`: the files declaring one `library` name.

use std::collections::HashMap;

use crate::directives_of::directives_of;
use resolve_dart_packages::LibraryCx;

/// The indexed .dart files declaring `library <name>;` (fork `libraryFilesNamed`, `dart-libraries.ts:556-570`), every
/// name found on first use. The context has no `fileContains`, so every .dart file's head is read then.
pub(crate) fn library_files_named(name: &str, cx: &mut LibraryCx<'_>) -> Vec<String> {
    if cx.memo.library_names.is_none() {
        let mut by_name: HashMap<String, Vec<String>> = HashMap::new();
        for file in cx.ctx.get_all_files().into_iter().filter(|file| file.ends_with(".dart")) {
            let declared = directives_of(&file, cx).and_then(|d| d.library_name.clone());
            if let Some(declared) = declared.filter(|declared| !declared.is_empty()) {
                by_name.entry(declared).or_default().push(file);
            }
        }
        cx.memo.library_names = Some(by_name);
    }
    cx.memo.library_names.as_ref().and_then(|by_name| by_name.get(name)).cloned().unwrap_or_default()
}
