// codechi:test rit
//! `ExactNameMemo::clear` forgets the files read, the package-object scan, the JS local bindings and the per-file
//! Kotlin scopes and C# aliases.

use std::collections::HashMap;
use std::sync::Arc;

use super::exact_name_memo::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

#[test]
fn a_cleared_memo_reads_files_again() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", "first\n");
    let memo = ExactNameMemo::default();
    assert!(memo.file(&ctx, "a.js").is_some());
    ctx.add_file("a.js", "second\n");
    memo.clear();
    assert_eq!(memo.file(&ctx, "a.js").map(|f| f.text.clone()).as_deref(), Some("second\n"));
}

#[test]
fn a_cleared_memo_scans_package_objects_again() {
    let memo = ExactNameMemo::default();
    memo.package_objects(|| HashMap::from([("first".to_owned(), Vec::new())]));
    memo.clear();
    let rescanned = memo.package_objects(|| HashMap::from([("second".to_owned(), Vec::new())]));
    assert!(rescanned.contains_key("second") && !rescanned.contains_key("first"));
}

#[test]
fn a_cleared_memo_forgets_js_local_bindings() {
    let memo = ExactNameMemo::default();
    memo.local_bindings.lock().unwrap().insert(("a.js".to_owned(), "x".to_owned()), true);
    memo.clear();
    assert!(memo.local_bindings.lock().unwrap().is_empty());
}

/// Each row: a per-file memo, an entry put in it, and whether the memo holds that entry.
#[test]
fn a_cleared_memo_forgets_per_file_scopes() {
    type Fill = fn(&ExactNameMemo);
    type Holds = fn(&ExactNameMemo) -> bool;
    let rows: [(&str, Fill, Holds); 2] = [
        (
            "Kotlin file scopes",
            |m| drop(m.kotlin_file_scopes.lock().unwrap().insert("a.kt".to_owned(), Arc::default())),
            |m| m.kotlin_file_scopes.lock().unwrap().contains_key("a.kt"),
        ),
        (
            "C# using aliases",
            |m| drop(m.csharp.aliases.lock().unwrap().insert("a.cs".to_owned(), Arc::default())),
            |m| m.csharp.aliases.lock().unwrap().contains_key("a.cs"),
        ),
    ];
    for (label, fill, holds) in rows {
        let memo = ExactNameMemo::default();
        fill(&memo);
        assert!(holds(&memo), "{label} kept before clear");
        memo.clear();
        assert!(!holds(&memo), "{label} forgotten after clear");
    }
}
