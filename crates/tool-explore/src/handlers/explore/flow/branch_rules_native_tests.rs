// codechi:test zit
use super::branch_rules_native::branch_rules_native;
use super::branch_rules_web::branch_rules_web;

#[test]
fn native_grammars_keep_their_tuples_and_the_c_family_shares_one() {
    assert_eq!(
        branch_rules_native("go").unwrap().blocks,
        [
            "block",
            "expression_case",
            "default_case",
            "type_case",
            "communication_case",
            "source_file"
        ]
    );
    assert_eq!(
        branch_rules_native("kotlin").unwrap().bindings,
        ["property_declaration", "assignment"]
    );
    assert_eq!(branch_rules_native("csharp").unwrap().boundaries.len(), 11);
    let c = branch_rules_native("c").unwrap();
    assert_eq!(
        c.blocks,
        ["compound_statement", "case_statement", "translation_unit"]
    );
    for lang in ["cpp", "objc"] {
        assert_eq!(
            branch_rules_native(lang).unwrap().blocks,
            c.blocks,
            "{lang}"
        );
    }
    assert!(branch_rules_native("typescript").is_none());
    assert!(branch_rules_native("python").is_none());
}

#[test]
fn every_supported_language_is_served_by_exactly_one_of_the_two_sets() {
    for lang in [
        "typescript",
        "tsx",
        "javascript",
        "jsx",
        "swift",
        "python",
        "java",
        "kotlin",
        "csharp",
        "go",
        "c",
        "cpp",
        "objc",
    ] {
        assert!(
            branch_rules_web(lang).is_some() ^ branch_rules_native(lang).is_some(),
            "{lang}"
        );
    }
    assert!(branch_rules_web("rust").is_none() && branch_rules_native("rust").is_none());
}
