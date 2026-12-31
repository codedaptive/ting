// codechi:test rit
use super::ts_field_memo::TsFieldMemo;
use super::ts_wrapper_returns_argument::ts_wrapper_returns_argument;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};
use std::collections::HashSet;

const FILE: &str = "src/vouch.ts";

/// Whether Child (after Store and Base in `source`, its body `child_body`) has `this.<holder>.<method>` vouched for.
fn vouched(child_body: &str, holder: Option<&str>, method: &str) -> bool {
    let source = format!(
        "class Store {{\n add<T>(o: T): T {{ return o; }}\n}}\nclass Base {{\n _register<T>(o: T): T {{ return o; }} add<T>(o: T): T {{ return o; }}\n wrap<T>(o: T): Box {{}}\n}}\nclass Child extends Base {{\n{child_body}\n}}\n"
    );
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, &source);
    for (name, start, end) in [("Store", 1, 3), ("Base", 4, 7), ("Child", 8, 10)] {
        let mut n = node(name, NodeKind::Class, name, name, FILE, Language::Typescript, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    for (name, qn, line, sig) in [("add", "Store::add", 2, "(o: T): T"), ("add", "Base::add", 5, "(o: T): T"), ("_register", "Base::_register", 5, "(o: T): T"), ("wrap", "Base::wrap", 6, "(o: T): Box")] {
        let mut n = node(qn, NodeKind::Method, name, qn, FILE, Language::Typescript, line);
        n.end_line = line;
        n.signature = Some(sig.into());
        ctx.add_node(n);
    }
    let child = ctx.get_node_by_id("Child").unwrap();
    let r = uref("Child::run", "this.x.go", EdgeKind::Calls.into(), FILE, Language::Typescript, 9);
    let via = (holder.map(str::to_owned), method.to_owned());
    ts_wrapper_returns_argument(&child, &via, &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default(), &mut HashSet::new())
}

// Fork name-matcher.ts:30469,30474-30475: `this.<method>` inherited from a base that returns its argument.
#[test]
fn zut_inherited_pass_through_vouched() {
    assert!(vouched(" run() {}", None, "_register"));
}
// Fork :30474-30475,30729-30731: a method returning another type, or none of the name, is not vouched for.
#[test]
fn zut_other_return_or_absent_not_vouched() {
    assert!(!vouched(" run() {}", None, "wrap"));
    assert!(!vouched(" run() {}", None, "missing"));
}
// Fork :30470-30472: the holder field's class's method.
#[test]
fn zut_holder_type_method_vouched() {
    assert!(vouched(" _store: Store;", Some("_store"), "add"));
    assert!(!vouched(" _store: Store;", Some("_store"), "_register"));
}
// Fork :30474-30475: every overload on the nearest owner must return its argument.
#[test]
fn zut_mixed_overloads_not_vouched() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, "class Store {\n add<T>(o: T): T;\n add<T>(o: T): Box;\n}\nclass Child {\n _store: Store;\n}\n");
    let mut store = node("Store", NodeKind::Class, "Store", "Store", FILE, Language::Typescript, 1);
    store.end_line = 4;
    ctx.add_node(store);
    let mut child = node("Child", NodeKind::Class, "Child", "Child", FILE, Language::Typescript, 5);
    child.end_line = 7;
    ctx.add_node(child.clone());
    for (id, line, signature) in [("pass", 2, "(o: T): T"), ("box", 3, "(o: T): Box")] {
        let mut method = node(id, NodeKind::Method, "add", "Store::add", FILE, Language::Typescript, line);
        method.end_line = line;
        method.signature = Some(signature.into());
        ctx.add_node(method);
    }
    let r = uref("Child::run", "this.x.go", EdgeKind::Calls.into(), FILE, Language::Typescript, 6);
    let via = (Some("_store".to_string()), "add".to_string());
    assert!(!ts_wrapper_returns_argument(&child, &via, &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default(), &mut HashSet::new()));
}

// Fork :30472: a holder of a value's type or an array has no owner; nor one that is not declared.
#[test]
fn zut_holder_not_plain_type_not_vouched() {
    assert!(!vouched(" _store: typeof Store;", Some("_store"), "add"));
    assert!(!vouched(" _store: Store[];", Some("_store"), "add"));
    assert!(!vouched(" run() {}", Some("_store"), "add"));
}
// Fork :30396-30399,30470-30475: an unimported injector gives its holder no owner.
#[test]
fn zut_injected_holder_not_vouched() {
    assert!(!vouched(" _store = inject(Store);", Some("_store"), "add"));
}
