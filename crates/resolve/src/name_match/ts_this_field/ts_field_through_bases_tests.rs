// codechi:test rit
use super::ts_field_memo::TsFieldMemo;
use super::ts_field_read::TsFieldRead;
use super::ts_field_through_bases::ts_field_through_bases;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const FILE: &str = "src/bases.ts";

fn class(name: &str, start: u32, end: u32) -> Node {
    let mut n = node(name, NodeKind::Class, name, name, FILE, Language::Typescript, start);
    n.end_line = end;
    n
}

/// `field` read from Child (lines 4-6), its base Base (lines 1-3) declaring `next: Other`, `depth` classes up.
fn through(child_body: &str, field: &str, depth: usize) -> Option<(TsFieldRead, String)> {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, &format!("class Base {{\n next: Other;\n}}\nclass Child extends Base {{\n{child_body}\n}}\n"));
    ctx.add_node(class("Base", 1, 3));
    let child = class("Child", 4, 6);
    ctx.add_node(child.clone());
    let r = uref("Child::run", "this.next.go", EdgeKind::Calls.into(), FILE, Language::Typescript, 5);
    ts_field_through_bases(&child, field, &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default(), depth)
        .map(|(read, declaring)| (read, declaring.name))
}

// Fork name-matcher.ts:30899-30900: the class's own declaration, with the class itself as declarer.
#[test] fn zut_through_bases_own_field() {
    assert_eq!(through(" next: Mine;", "next", 0), Some((TsFieldRead::Type("Mine".into()), "Child".into())));
}
// Fork :30902-30906: a field the class does not declare is read on its base, the base as declarer.
#[test] fn zut_through_bases_base_field() {
    assert_eq!(through(" run() {}", "next", 0), Some((TsFieldRead::Type("Other".into()), "Base".into())));
}
// Fork :30901: at TS_BASE_WALK_DEPTH (:30488, 10) the class is read but its bases are not.
#[test] fn zut_through_bases_stops_at_depth_ten() {
    assert_eq!(through(" run() {}", "next", 10), None);
}
// Fork :30901: one below the depth, the base is still read.
#[test] fn zut_through_bases_reads_base_at_depth_nine() {
    assert_eq!(through(" run() {}", "next", 9), Some((TsFieldRead::Type("Other".into()), "Base".into())));
}
// Fork :30378-30380,30899-30906: a wrapper no class declares is not vouched for, so Child declares nothing and
// Base's `next: Other` is read.
#[test] fn zut_through_bases_unvouched_wrapper_reads_base() {
    assert_eq!(through(" next = this._register(new Tool());", "next", 0), Some((TsFieldRead::Type("Other".into()), "Base".into())));
}
// Fork :30378-30381,30396-30399: an unimported injector reads on to Base.
#[test] fn zut_through_bases_unvouched_injector_reads_base() {
    assert_eq!(through(" next = inject(Tool);", "next", 0), Some((TsFieldRead::Type("Other".into()), "Base".into())));
}
// Fork :30137,30899-30900: a `typeof` value type is Unhandled and ends the walk.
#[test] fn zut_through_bases_typeof_ends_walk() {
    assert_eq!(through(" next: typeof Tool;", "next", 0), Some((TsFieldRead::Unhandled, "Child".into())));
}
// Fork :30908: a field no class up the chain declares.
#[test] fn zut_through_bases_absent_field_is_none() {
    assert_eq!(through(" run() {}", "missing", 0), None);
}
