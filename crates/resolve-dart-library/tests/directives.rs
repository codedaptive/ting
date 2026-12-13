//! A missing file has no directives, distinct from a readable file with no imports.

use resolve_base_model::context::MemoryContext;
use resolve_dart_library::dart_import_prefixes;
use resolve_name_memo::ExactNameMemo;

#[test]
fn dart_an_unreadable_file_has_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/empty.dart", "");
    let memo = ExactNameMemo::default();
    for path in ["lib/missing.dart", "lib/empty.dart"] {
        assert!(dart_import_prefixes(path, &ctx, &memo).is_empty());
    }
    let libraries = memo.dart.libraries.lock().unwrap();
    assert!(libraries.directives["lib/missing.dart"].is_none());
    assert!(libraries.directives["lib/empty.dart"].is_some());
}
