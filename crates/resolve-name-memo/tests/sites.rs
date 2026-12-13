use resolve_base_model::context::MemoryContext;
use resolve_language_fake::call;
use resolve_name_memo::{has_no_receiver_on_line, is_receiver_less_call, kotlin_file_scope, ref_line, ExactNameMemo};
use shared_model::{Language, ReferenceKind};
use std::sync::Arc;

#[test]
fn source_sites_count_utf16_and_strip_cr() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("file", "😀 run()\r\nobj.run()");
    let memo = ExactNameMemo::default();
    let mut r = call("run", Language::Csharp);
    r.column = 3;
    assert_eq!(ref_line(&r, &ctx, &memo), Some(("😀 run()".into(), 5)));
    assert!(has_no_receiver_on_line(&r, &ctx, &memo));
    assert!(is_receiver_less_call(&r, &ctx, &memo));
    r.line = 2;
    r.column = 4;
    assert!(!has_no_receiver_on_line(&r, &ctx, &memo));
    assert!(!is_receiver_less_call(&r, &ctx, &memo));
    r.column = 7;
    assert!(!has_no_receiver_on_line(&r, &ctx, &memo));
    r.reference_name = "unknown".into();
    assert!(!has_no_receiver_on_line(&r, &ctx, &memo));
}

#[test]
fn absent_lines_and_non_calls_are_distinct() {
    let mut ctx = MemoryContext::default();
    let memo = ExactNameMemo::default();
    let mut r = call("run", Language::Javascript);
    assert!(ref_line(&r, &ctx, &memo).is_none());
    assert!(has_no_receiver_on_line(&r, &ctx, &memo));
    assert!(!is_receiver_less_call(&r, &ctx, &memo));
    ctx.add_file("file", "run()");
    assert!(memo.file(&ctx, "file").is_none());
    memo.clear();
    assert!(is_receiver_less_call(&r, &ctx, &memo));
    for line in [0, 2] {
        r.line = line;
        assert!(ref_line(&r, &ctx, &memo).is_none());
    }
    r.line = 1;
    r.reference_kind = ReferenceKind::FunctionRef;
    assert!(!is_receiver_less_call(&r, &ctx, &memo));
    r = call("x.run", Language::Javascript);
    assert!(!is_receiver_less_call(&r, &ctx, &memo));
}

#[test]
fn cached_scopes_are_replaced_on_clear() {
    let mut ctx = MemoryContext::default();
    let memo = ExactNameMemo::default();
    assert!(kotlin_file_scope("file", &ctx, &memo).pkg.is_empty());
    ctx.add_file("file", "package org.demo\nimport a.b.Foo as Bar\nimport a.other.*");
    assert!(kotlin_file_scope("file", &ctx, &memo).pkg.is_empty());
    memo.clear();
    let scope = kotlin_file_scope("file", &ctx, &memo);
    assert_eq!(scope.pkg, "org.demo");
    assert!(scope.imports.contains("a.b.Foo"));
    assert!(scope.stars.contains("a.other"));
    let held = memo.package_objects(Default::default);
    assert!(Arc::ptr_eq(&held, &memo.package_objects(|| panic!("cached"))));
    memo.python.code.lock().unwrap().insert("file".into(), Default::default());
    memo.python.clear();
    assert!(memo.python.code.lock().unwrap().is_empty());
    memo.clear();
    assert!(!Arc::ptr_eq(&held, &memo.package_objects(Default::default)));
}
