// codechi:test rit
//! Program structure, call sites and COPY statements.
use super::cobol_support::{contains, extract, node, reference, PROGRAM};
use ::shared::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn zit_cobol_program_module() {
    let result = extract("TESTPROG.cbl", PROGRAM);
    node(&result, NodeKind::Module, "TESTPROG", 1, 27);
}

#[test]
fn zit_cobol_section_paragraph_extents() {
    let result = extract("TESTPROG.cbl", PROGRAM);
    let section = node(&result, NodeKind::Function, "MAIN-SECTION", 11, 27);
    assert_eq!(section.signature.as_deref(), Some("SECTION"));
    let main = node(&result, NodeKind::Function, "0000-MAIN", 12, 18);
    assert_eq!(main.qualified_name, "TESTPROG::MAIN-SECTION::0000-MAIN");
    contains(&result, section, main);
    node(&result, NodeKind::Function, "2000-PROCESS", 21, 23);
}

#[test]
fn zit_cobol_perform_go_to_and_literal_calls() {
    let result = extract("TESTPROG.cbl", PROGRAM);
    for (name, line) in [("1000-INIT", 13), ("2000-PROCESS", 14), ("2000-EXIT", 14), ("CBACT01C", 15), ("9999-END", 17), ("COCOM01C", 22)] {
        reference(&result, EdgeKind::Calls, name, line);
    }
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == "WS-FLAG"));
}

#[test]
fn zit_cobol_copy_import() {
    let result = extract("TESTPROG.cbl", PROGRAM);
    let import = node(&result, NodeKind::Import, "CVACT01Y", 9, 9);
    assert_eq!(import.signature.as_deref(), Some("COPY CVACT01Y."));
    reference(&result, EdgeKind::Imports, "CVACT01Y", 9);
}

#[test]
fn zit_cobol_data_items_nested_and_condition() {
    let result = extract("TESTPROG.cbl", PROGRAM);
    let group = node(&result, NodeKind::Variable, "WS-TOTALS", 5, 7);
    let field = node(&result, NodeKind::Field, "WS-COUNT", 6, 7);
    let condition = node(&result, NodeKind::Constant, "WS-DONE", 7, 7);
    node(&result, NodeKind::Variable, "WS-FLAG", 8, 8);
    assert_eq!(field.qualified_name, "TESTPROG::WS-TOTALS::WS-COUNT");
    contains(&result, group, field);
    contains(&result, field, condition);
}
