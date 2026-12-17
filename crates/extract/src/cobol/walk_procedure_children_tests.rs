// codechi:test zut
use super::test_support::{containment, named, run, symbols, PROGRAM};
use ::shared::NodeKind;

/// Fork answer for `PROGRAM`: the section runs to the division's end; each paragraph to the line before the next
/// header; paragraphs are contained by the open section.
#[test]
fn zut_sections_and_paragraphs_get_rebuilt_extents() {
    let result = run("prog.cbl", PROGRAM);
    let functions: Vec<_> = symbols(&result).into_iter().filter(|s| s.0 == NodeKind::Function).collect();
    assert_eq!(
        functions,
        [
            (NodeKind::Function, "MAIN-SECTION", 11, 19),
            (NodeKind::Function, "0000-MAIN", 12, 17),
            (NodeKind::Function, "9999-END", 18, 19),
        ]
    );
    assert_eq!(named(&result, "MAIN-SECTION").signature.as_deref(), Some("SECTION"));
    assert_eq!(named(&result, "0000-MAIN").signature, None);
    assert_eq!(named(&result, "9999-END").qualified_name, "TESTPROG::MAIN-SECTION::9999-END");
}

/// A second section closes the first: its paragraphs are contained by the second, and the first ends on the line
/// before the second's header.
#[test]
fn zut_a_section_closes_the_one_before() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. S.\n       PROCEDURE DIVISION.\n       A-SEC SECTION.\n       A1.\n           EXIT.\n       B-SEC SECTION.\n       B1.\n           EXIT.\n";
    let result = run("s.cbl", source);
    let functions: Vec<_> = symbols(&result).into_iter().filter(|s| s.0 == NodeKind::Function).collect();
    assert_eq!(
        functions,
        [
            (NodeKind::Function, "A-SEC", 4, 6),
            (NodeKind::Function, "A1", 5, 6),
            (NodeKind::Function, "B-SEC", 7, 9),
            (NodeKind::Function, "B1", 8, 9),
        ]
    );
    let edges = containment(&result);
    for edge in [("S", "A-SEC"), ("A-SEC", "A1"), ("S", "B-SEC"), ("B-SEC", "B1")] {
        assert!(edges.contains(&edge), "{edge:?} in {edges:?}");
    }
}
