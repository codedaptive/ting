//! `dart_import_prefixes`: the import prefixes a Dart file can write.

use std::collections::HashSet;
use std::sync::Arc;

use crate::directives_of::directives_of;
use resolve_dart_packages::LibraryCx;
use crate::library_of::library_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// At most this many files up a part chain lend their imports (fork `dart-libraries.ts:782`), the bound `scope_of`
/// keeps too, so a cycle of parts ends.
const PART_HOPS: usize = 32;

/// The import prefixes a name written in `from_file` can stand for: the `p` of `import '…' as p` and `deferred as p`
/// (fork `dartImportPrefixes`, `dart-libraries.ts:774-789`), read from the imports of its library, which a part
/// takes from the file it is `part of`, up the chain of parents `library_of` records. Kept in the library model's
/// memo per file until `DartMemo::clear`.
pub fn dart_import_prefixes(
    from_file: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<HashSet<String>> {
    LibraryCx::with(ctx, memo, |cx| {
        if let Some(known) = cx.memo.prefixes.get(from_file) {
            return known.clone();
        }
        // Records each part's parent, a library in no package included.
        library_of(from_file, cx);
        let mut prefixes = HashSet::new();
        let mut file = Some(from_file.to_owned());
        for _ in 0..PART_HOPS {
            let Some(current) = file else {
                break;
            };
            if let Some(directives) = directives_of(&current, cx) {
                prefixes.extend(directives.imports.iter().filter_map(|import| import.prefix.clone()));
            }
            file = cx.memo.parent_of.get(&current).cloned();
        }
        let prefixes = Arc::new(prefixes);
        cx.memo.prefixes.insert(from_file.to_owned(), prefixes.clone());
        prefixes
    })
}
