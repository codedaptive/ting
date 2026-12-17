use resolve_context_memory::MemoryContext;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_base_model::types::{ResolvedBy, ResolvedRef};
use resolve_go_memo::GoMemo;
use resolve_scope_data::RustMemo;
use resolve_visibility::*;
use shared_model::{EdgeKind, Language, NodeKind, Visibility};

#[test]
fn private_targets_stay_local_even_for_a_fresh_memo() {
    let ctx = MemoryContext::default();
    let go = GoMemo::default();
    let rust = RustMemo::default();
    let r = uref("caller", "run", EdgeKind::Calls.into(), "a.kt", Language::Kotlin, 1);
    let mut target = node("n", NodeKind::Method, "run", "Foo::run", "a.kt", r.language, 1);
    target.visibility = Some(Visibility::Private);
    assert!(private_is_file_local(r.language));
    assert!(!private_is_file_local(Language::Go));
    assert!(is_visible_target_with_rust(&target, &r, &ctx, &rust, &go));
    target.file_path = "b.kt".into();
    assert!(!is_visible_target_with_rust(&target, &r, &ctx, &rust, &go));
    assert!(!is_visible_across_files(&target, &r, &ctx, &go));
    target.visibility = None;
    assert!(is_visible_across_files(&target, &r, &ctx, &go));
    target.file_path = "tests/FooTest.kt".into();
    assert!(!is_visible_across_files(&target, &r, &ctx, &go));
}

#[test]
fn script_and_suite_names_are_not_interchangeable() {
    let ctx = MemoryContext::default();
    assert!(is_test_suite_path("tests/FooTest.kt"));
    assert!(!is_test_suite_path("src/ConnectionSpec.java"));
    assert!(is_minified_script("src/Vendor.MIN.JS", &ctx));
    assert!(!is_minified_script("src/min.ts", &ctx));
}

#[test]
fn language_gate_checks_the_selected_target_only() {
    let mut ctx = MemoryContext::default();
    let target = node("py", NodeKind::Function, "run", "run", "a.py", Language::Python, 1);
    let r = uref("caller", "run", EdgeKind::Calls.into(), "a.ts", Language::Typescript, 1);
    let found = Some(ResolvedRef::new(&r, "py", 0.9, ResolvedBy::ExactMatch));
    assert_eq!(gate_language_match(None, &r, &ctx), None);
    assert_eq!(gate_language_match(found.clone(), &r, &ctx), found);
    assert!(is_lexically_reachable(&target, &r, &ctx));
    ctx.add_node(target);
    assert_eq!(gate_language_match(found, &r, &ctx), None);
}

#[test]
fn go_cross_directory_names_need_an_ascii_capital() {
    let ctx = MemoryContext::default();
    let go = GoMemo::default();
    let r = uref("c", "run", EdgeKind::Calls.into(), "a/file.go", Language::Go, 1);
    let mut target = node("n", NodeKind::Function, "run", "run", "b/file.go", Language::Go, 1);
    assert!(!is_go_name_visible(&target, &r, &ctx, &go));
    target.name = "Run".into();
    assert!(is_go_name_visible(&target, &r, &ctx, &go));
}

#[test]
fn globals_belong_to_the_translation_unit() {
    for suffix in ["c", "CC", "cpp", "cxx", "C++", "m", "MM"] {
        assert!(is_c_source_file(&format!("lib.{suffix}")));
    }
    assert!(!is_c_source_file("lib.h"));
    assert!(!is_c_source_file("lib"));
    let r = uref("caller", "value", EdgeKind::References.into(), "a.m", Language::Objc, 1);
    let mut n = node("n", NodeKind::Variable, "value", "value", "b.m", r.language, 1);
    assert!(is_objc_file_local_elsewhere(&n, &r));
    n.file_path = "a.m".into();
    assert!(!is_objc_file_local_elsewhere(&n, &r));
    n.file_path = "b.h".into();
    assert!(!is_objc_file_local_elsewhere(&n, &r));
    n.file_path = "b.m".into();
    n.kind = NodeKind::Method;
    assert!(!is_objc_file_local_elsewhere(&n, &r));
}

#[test]
fn framework_targets_use_file_then_directory_then_preference() {
    let lang = Language::Java;
    let mut r = uref("caller", "Box", EdgeKind::References.into(), "src/a", lang, 1);
    let mut ctx = MemoryContext::default();
    let kinds = [NodeKind::Class];
    let dirs = ["preferred/"];
    assert!(framework_result(&r, &ctx, &kinds, &dirs, 0.7).is_none());
    for path in ["other/b", "preferred/b", "src/b", "src/a"] {
        let n = node(path, NodeKind::Class, "Box", "Box", path, lang, 1);
        assert!(is_name_pick_eligible(&n, &r, &ctx));
        ctx.add_node(n);
        assert_eq!(pick_by_name_and_kind(&r, &kinds, &dirs, &ctx).as_deref(), Some(path));
    }
    assert!(pick_by_name_and_kind(&r, &[], &dirs, &ctx).is_none());
    let result = framework_result(&r, &ctx, &kinds, &dirs, 0.7).unwrap();
    assert_eq!(result.target_node_id, "src/a");
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
    assert_eq!(result.confidence, 0.7);
    r.reference_kind = EdgeKind::Implements.into();
    let caller = node("caller", NodeKind::Class, "Box", "Box", "src/a", lang, 1);
    assert!(!is_name_pick_eligible(&caller, &r, &ctx));
}
