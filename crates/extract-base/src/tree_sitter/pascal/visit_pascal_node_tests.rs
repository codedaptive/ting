// codechi:test zut
use super::pascal_test_extractor_tests_support::{contains, extract, node};
use ::shared::{Language, NodeKind};

// extraction.test.ts:5577, 5587
#[test]
fn pascal_unit_is_a_module() {
    let result = extract("unit Test;\ninterface\nimplementation\nend.");
    let file = node(&result, NodeKind::File, "Test.pas", 1, 4);
    let module = node(&result, NodeKind::Module, "Test", 1, 4);
    assert_eq!(module.name, "Test");
    assert_eq!(module.language, Language::Pascal);
    contains(&result, file, module);
}

// extraction.test.ts:5587
#[test]
fn pascal_program_is_a_module() {
    let result = extract("program MyApp;\nbegin\nend.");
    let module = node(&result, NodeKind::Module, "MyApp", 1, 3);
    assert_eq!(module.name, "MyApp");
    assert_eq!(module.language, Language::Pascal);
}

// tree-sitter.ts:1619-1622, 8972-8977
#[test]
fn pascal_handled_declaration_is_not_duplicated_by_generic_dispatch() {
    let result = extract("unit Test;\ninterface\ntype\n  TUserName = string;\nimplementation\nend.");
    let alias = node(&result, NodeKind::TypeAlias, "TUserName", 4, 4);
    assert_eq!(alias.name, "TUserName");
    assert_eq!(result.nodes.iter().filter(|n| n.name == "TUserName").count(), 1);
}
