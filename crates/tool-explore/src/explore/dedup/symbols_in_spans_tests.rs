// codechi:test rit
use super::*;
use ::shared::Language;
use ::shared::NodeKind;
use crate::explore::session::ExploreLineRange;
use ::tool_support::project::test_project::node;

#[test]
fn names_only_overlapping_definitions_once_in_input_order() {
    let make = |id: &str, name: &str, kind, start, end| {
        let mut n = node(id, kind, "a.rs", Language::Rust);
        n.name = name.into();
        n.start_line = start;
        n.end_line = end;
        n
    };
    let nodes = [
        make("a", "inside", NodeKind::Function, 10, 20),
        make("b", "outside", NodeKind::Function, 1, 9),
        make("c", "imported", NodeKind::Import, 12, 12),
        make("d", "exported", NodeKind::Export, 12, 12),
        make("e", "inside", NodeKind::Method, 15, 30),
        make("f", "touching", NodeKind::Class, 20, 40),
        make("g", "zeroEnd", NodeKind::Function, 11, 0),
    ];
    assert_eq!(
        symbols_in_spans(&nodes, &[ExploreLineRange { start: 10, end: 20 }]),
        ["inside", "touching", "zeroEnd"]
    );
    assert!(symbols_in_spans(&nodes, &[]).is_empty());
    assert!(symbols_in_spans(&[], &[ExploreLineRange { start: 1, end: 2 }]).is_empty());
}
