// codechi:test zit
//! `sort_level`: extends before implements, then name, file and line, as `locale_compare` orders them.

use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use crate::graph::test_support::edge;
use crate::graph::test_support::node;

use super::hierarchy_edges::to_entry;
use super::level_order::sort_level;

#[test]
fn a_level_sorts_extends_first_then_name_then_file_then_line() {
    let ts = Language::Typescript;
    let entry = |id: &str, name: &str, path: &str, line, kind| {
        to_entry(
            node(id, NodeKind::Class, name, name, path, ts, line),
            1,
            "focus",
            edge(id, "focus", kind, None),
        )
    };
    let mut level = vec![
        entry("i", "Alpha", "src/a.ts", 1, EdgeKind::Implements),
        entry("late", "Beta", "src/h/x.ts", 9, EdgeKind::Extends),
        entry("early", "Beta", "src/h/x.ts", 2, EdgeKind::Extends),
        entry("v2", "Beta", "src/h_v2/x.ts", 5, EdgeKind::Extends),
    ];
    sort_level(&mut level);
    let ids: Vec<&str> = level.iter().map(|e| e.node.id.as_str()).collect();
    assert_eq!(ids, ["v2", "early", "late", "i"]);
}
