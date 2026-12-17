// codechi:test zut
use super::branch_rules_web::branch_rules_web;

#[test]
fn web_grammars_keep_their_scope_tuples_and_the_native_ones_get_none() {
    let ts = branch_rules_web("typescript").unwrap();
    assert_eq!(
        ts.boundaries,
        [
            "function_declaration",
            "method_definition",
            "generator_function_declaration",
            "class_declaration",
            "class_body",
            "class",
            "program"
        ]
    );
    assert_eq!(
        ts.blocks,
        [
            "statement_block",
            "program",
            "switch_case",
            "switch_default"
        ]
    );
    for lang in ["tsx", "javascript", "jsx"] {
        assert_eq!(
            branch_rules_web(lang).unwrap().boundaries,
            ts.boundaries,
            "{lang}"
        );
    }
    assert_eq!(
        branch_rules_web("python").unwrap().boundaries,
        ["function_definition", "class_definition", "module"]
    );
    assert_eq!(
        branch_rules_web("java").unwrap().blocks,
        [
            "block",
            "switch_block_statement_group",
            "program",
            "constructor_body"
        ]
    );
    assert!(branch_rules_web("go").is_none());
    assert!(branch_rules_web("rust").is_none());
}
