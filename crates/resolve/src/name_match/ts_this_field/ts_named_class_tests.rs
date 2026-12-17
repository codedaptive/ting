// codechi:test rit
use super::ts_field_memo::TsFieldMemo;
use super::ts_named_class::ts_named_class;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn named(ctx: &MemoryContext, name: &str) -> Option<String> {
    let from = node("from", NodeKind::Class, "Child", "Child", "a.ts", Language::Typescript, 1);
    let r = uref("caller", "this.x.y", EdgeKind::Calls.into(), "b.ts", Language::Typescript, 2);
    ts_named_class(name, &from, &r, ctx, &JsImportResolver::new(), &TsFieldMemo::default()).map(|n| n.id)
}

// Fork name-matcher.ts:30933-30934: without an import, the first class of that name in `from`'s file.
#[test]
fn zut_unimported_name_is_the_files_first_class() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("elsewhere", NodeKind::Class, "Base", "Base", "b.ts", Language::Typescript, 1));
    ctx.add_node(node("iface", NodeKind::Interface, "Base", "Base", "a.ts", Language::Typescript, 3));
    ctx.add_node(node("first", NodeKind::Class, "Base", "Base", "a.ts", Language::Typescript, 5));
    ctx.add_node(node("second", NodeKind::Class, "Base", "Base", "a.ts", Language::Typescript, 9));
    assert_eq!(named(&ctx, "Base").as_deref(), Some("first"));
}

// Fork name-matcher.ts:30933-30934 searches only the declaring file when there is no import.
#[test]
fn zut_unimported_name_declared_only_in_another_file_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("elsewhere", NodeKind::Class, "Base", "Base", "b.ts", Language::Typescript, 1));
    assert_eq!(named(&ctx, "Base"), None);
}
// Fork :30934 takes classes only: a component or interface of the name is no base here.
#[test]
fn zut_unimported_non_class_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("iface", NodeKind::Interface, "Base", "Base", "a.ts", Language::Typescript, 3));
    ctx.add_node(node("comp", NodeKind::Component, "Base", "Base", "a.ts", Language::Typescript, 5));
    assert_eq!(named(&ctx, "Base"), None);
}
// Fork :30919-30938 keeps the class per file and name; here not for a Python `from`, whose probe reads `r`'s position.
#[test]
fn zut_named_class_memo_skips_python() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("first", NodeKind::Class, "Base", "Base", "a.ts", Language::Typescript, 5));
    ctx.add_node(node("py", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 5));
    let r = uref("caller", "this.x.y", EdgeKind::Calls.into(), "b.ts", Language::Typescript, 2);
    let (imports, memo) = (JsImportResolver::new(), TsFieldMemo::default());
    let ts_from = node("from", NodeKind::Class, "Child", "Child", "a.ts", Language::Typescript, 1);
    let found = ts_named_class("Base", &ts_from, &r, &ctx, &imports, &memo).map(|n| n.id);
    assert_eq!(found.as_deref(), Some("first"));
    assert_eq!(memo.named_classes.lock().unwrap().len(), 1);
    let py_from = node("from_py", NodeKind::Class, "Child", "Child", "a.py", Language::Python, 1);
    let found = ts_named_class("Base", &py_from, &r, &ctx, &imports, &memo).map(|n| n.id);
    assert_eq!(found.as_deref(), Some("py"));
    assert_eq!(memo.named_classes.lock().unwrap().len(), 1);
    assert_eq!(memo.position_probes.load(std::sync::atomic::Ordering::Relaxed), 1);
}
