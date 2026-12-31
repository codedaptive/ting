// codechi:test rit
use super::ts_class_methods::ts_class_methods;
use super::ts_field_memo::TsFieldMemo;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const FILE: &str = "src/methods.ts";
const SOURCE: &str = "class Root {\n add() {}\n}\nclass Base extends Root {\n add() {}\n add(x) {}\n}\nclass Mid extends Base {\n run() {}\n}\nclass Leaf extends Mid {\n run() {}\n}\n";

fn context() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, SOURCE);
    for (name, start, end) in [("Root", 1, 3), ("Base", 4, 7), ("Mid", 8, 10), ("Leaf", 11, 13)] {
        let mut n = node(name, NodeKind::Class, name, name, FILE, Language::Typescript, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    for (id, name, qn, line) in [
        ("root-add", "add", "Root::add", 2), ("base-add", "add", "Base::add", 5), ("base-add-x", "add", "Base::add", 6),
        ("mid-run", "run", "Mid::run", 9), ("leaf-run", "run", "Leaf::run", 12), ("stray-add", "add", "Other::add", 9),
    ] {
        let mut n = node(id, NodeKind::Method, name, qn, FILE, Language::Typescript, line);
        n.end_line = line;
        ctx.add_node(n);
    }
    ctx
}

/// The ids of the methods named `name` found from class `class`, `depth` classes up.
fn methods(class: &str, name: &str, depth: usize) -> Vec<String> {
    let ctx = context();
    let cls = ctx.get_node_by_id(class).unwrap();
    let r = uref("Leaf::run", "this.x.go", EdgeKind::Calls.into(), FILE, Language::Typescript, 12);
    let mut ids: Vec<String> =
        ts_class_methods(&cls, name, &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default(), depth).into_iter().map(|n| n.id).collect();
    ids.sort();
    ids
}

// Fork name-matcher.ts:30496-30499: the class's own methods of the name, every one.
#[test]
fn zut_own_methods_all_returned() {
    assert_eq!(methods("Base", "add", 0), ["base-add", "base-add-x"]);
}
// Fork :30500-30506: the nearest class up that declares one, not the class above it; a method within the class's
// lines but qualified for another owner is not its own.
#[test]
fn zut_nearest_base_methods() {
    assert_eq!(methods("Leaf", "add", 0), ["base-add", "base-add-x"]);
}
// Fork :30499: at TS_BASE_WALK_DEPTH the bases are not read.
#[test]
fn zut_depth_limit_stops_walk() {
    assert!(methods("Leaf", "add", 10).is_empty());
    assert_eq!(methods("Leaf", "add", 8), ["base-add", "base-add-x"]);
}
// Fork :30506: no class up the chain declares the name.
#[test]
fn zut_absent_method_is_empty() {
    assert!(methods("Leaf", "missing", 0).is_empty());
}
