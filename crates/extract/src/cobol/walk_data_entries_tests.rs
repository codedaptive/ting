// codechi:test zut
use super::test_support::{containment, named, run, symbols, WRITES};
use ::shared::NodeKind;

/// Fork answer for `WRITES`: FILLER is skipped but its 88 attaches to the open group, the 66 is top level, and
/// signatures are the collapsed entries.
#[test]
fn zut_data_entries_nest_by_level() {
    let result = run("prog2.cbl", WRITES);
    let data: Vec<_> = symbols(&result).into_iter().filter(|s| s.0 != NodeKind::Function).collect();
    assert_eq!(
        data,
        [
            (NodeKind::Module, "QPROG", 1, 26),
            (NodeKind::Import, "QBOOK", 5, 5),
            (NodeKind::Variable, "WS-A", 6, 9),
            (NodeKind::Constant, "WS-F", 8, 8),
            (NodeKind::Field, "WS-B", 9, 9),
            (NodeKind::Variable, "WS-R", 10, 10),
            (NodeKind::Variable, "WS-T", 11, 11),
        ]
    );
    let edges = containment(&result);
    for edge in [("WS-A", "WS-F"), ("WS-A", "WS-B"), ("QPROG", "WS-R"), ("QPROG", "WS-T")] {
        assert!(edges.contains(&edge), "{edge:?} in {edges:?}");
    }
    assert_eq!(named(&result, "WS-F").qualified_name, "QPROG::WS-A::WS-F");
    assert_eq!(named(&result, "WS-T").signature.as_deref(), Some("01 WS-T PIC X(4) VALUE 'AB01'"));
}
