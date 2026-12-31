// codechi:test zit
use super::pascal_test_extractor_tests_support::{extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

// tree-sitter.ts:9073-9092: a program's main block and a unit's initialization are walked for the file's calls.
#[test]
fn a_program_block_and_an_initialization_call_from_the_file() {
    let program = extract("program P;\nbegin\n  Work(1);\nend.");
    let file = node(&program, NodeKind::File, "Test.pas", 1, 4);
    reference(&program, file, "Work", EdgeKind::Calls, 3);
    let unit = extract("unit Test;\ninterface\nimplementation\ninitialization\n  Setup(1);\nfinalization\n  Teardown(2);\nend.");
    let file = node(&unit, NodeKind::File, "Test.pas", 1, 8);
    reference(&unit, file, "Setup", EdgeKind::Calls, 5);
    reference(&unit, file, "Teardown", EdgeKind::Calls, 7);
}

// Outside a routine the block gets a scope declaring only `result`, closed again when it is done; inside one it
// gets none.
#[test]
fn the_outside_scope_is_opened_only_outside_a_routine_and_closed_after() {
    use super::pascal_probe_tests_support::{find, with_pascal};
    use super::PascalScope;
    let source = "program P;\nbegin\n  Work(1);\nend.";
    let (outside, inside) = with_pascal(source, |ctx, root| {
        let block = find(root, "block", 0);
        ctx.visit_pascal_outer_block(block);
        let outside = ctx.pascal.scopes.len();
        ctx.pascal.scopes.push(PascalScope { routine: Some("run".into()), ..PascalScope::default() });
        ctx.visit_pascal_outer_block(block);
        (outside, ctx.pascal.scopes.clone())
    });
    assert_eq!(outside, 0);
    assert_eq!(inside, vec![PascalScope { routine: Some("run".into()), ..PascalScope::default() }]);
}
