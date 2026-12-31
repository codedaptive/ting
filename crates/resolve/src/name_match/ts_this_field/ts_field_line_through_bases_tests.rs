// codechi:test rit
use super::ts_field_line_through_bases::ts_field_line_through_bases;
use super::ts_field_memo::TsFieldMemo;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};
use std::collections::HashSet;

const FILE: &str = "src/lines.ts";

/// `field`'s type and declaring class read from Child (lines 4-6, its body `child_body`) over Base (lines 1-3,
/// `next: Other[]`), the pairs in `reading` already being read, and whether `reading` is as it was afterwards.
fn through(child_body: &str, field: &str, reading: &[(&str, &str)]) -> (Option<(String, bool, String)>, bool) {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, &format!("class Base {{\n next: Other[];\n}}\nclass Child extends Base {{\n{child_body}\n}}\n"));
    for (name, start, end) in [("Base", 1, 3), ("Child", 4, 6)] {
        let mut n = node(name, NodeKind::Class, name, name, FILE, Language::Typescript, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    let child = ctx.get_node_by_id("Child").unwrap();
    let r = uref("Child::run", "this.next.go", EdgeKind::Calls.into(), FILE, Language::Typescript, 5);
    let before: HashSet<(String, String)> = reading.iter().map(|&(c, f)| (c.to_owned(), f.to_owned())).collect();
    let mut set = before.clone();
    let found = ts_field_line_through_bases(&child, field, &r, &ctx, &JsImportResolver::new(), &TsFieldMemo::default(), 0, &mut set)
        .map(|(line, declaring)| (line.type_name, line.array, declaring.name));
    (found, set == before)
}

// Fork name-matcher.ts:30899-30906: the class's own line, with its array flag; the set is left as given.
#[test]
fn zut_own_line_read() {
    assert_eq!(through(" next: Mine;", "next", &[]), (Some(("Mine".into(), false, "Child".into())), true));
}
// Fork :30902-30906: the base's line, an array of `Other`.
#[test]
fn zut_base_line_read() {
    assert_eq!(through(" run() {}", "next", &[]), (Some(("Other".into(), true, "Base".into())), true));
}
// Fork :30324-30326: a class and field being read gives no declaration, so the base's is read.
#[test]
fn zut_pair_being_read_reads_base() {
    assert_eq!(through(" next: Mine;", "next", &[("Child", "next")]), (Some(("Other".into(), true, "Base".into())), true));
}
// Fork :30324-30326: only that pair; another field of the class is read.
#[test]
fn zut_other_pair_being_read_does_not_block() {
    assert_eq!(through(" next: Mine;", "next", &[("Child", "other")]), (Some(("Mine".into(), false, "Child".into())), true));
}
