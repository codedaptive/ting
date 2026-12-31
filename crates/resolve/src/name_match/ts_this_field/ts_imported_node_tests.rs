// codechi:test rit
use super::ts_imported_node::ts_imported_node;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// What `written` resolves to through `src/a.ts`'s imports, `src/a.ts` holding `source` and `src/x.ts` declaring
/// the class `X`; the node's id, or None inside when the import resolves to nothing.
fn imported(source: &str, written: &str) -> Option<Option<String>> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.ts", source);
    ctx.add_file("src/x.ts", "export class X {\n}\n");
    let mut x = node("x-class", NodeKind::Class, "X", "X", "src/x.ts", Language::Typescript, 1);
    x.end_line = 2;
    x.is_exported = Some(true);
    ctx.add_node(x);
    let from = node("from", NodeKind::Class, "Child", "Child", "src/a.ts", Language::Typescript, 2);
    let r = uref("caller", "this.x.go", EdgeKind::Calls.into(), "src/b.ts", Language::Typescript, 3);
    ts_imported_node(written, &from, &r, &ctx, &JsImportResolver::new()).map(|found| found.map(|n| n.id))
}

// Fork name-matcher.ts:30562,30573-30575: the file imports `X` from './x', which resolves to x.ts's class.
#[test] fn zut_imported_name_resolves_to_its_node() {
    assert_eq!(imported("import { X } from './x';\nclass Child extends X {\n}\n", "X"), Some(Some("x-class".into())));
}
// Fork :30562: a file with no import of the name has no mapping, so no import answer.
#[test] fn zut_unimported_name_is_none() {
    assert_eq!(imported("class Child extends X {\n}\n", "X"), None);
}
// Fork :30573-30575: an import of `Y`, which x.ts does not declare, resolves to nothing.
#[test] fn zut_import_resolving_to_nothing_is_some_none() {
    assert_eq!(imported("import { Y } from './x';\nclass Child extends Y {\n}\n", "Y"), Some(None));
}
