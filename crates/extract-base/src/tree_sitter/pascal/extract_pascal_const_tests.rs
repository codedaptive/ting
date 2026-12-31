// codechi:test zut
use super::pascal_test_extractor_tests_support::{contains, extract, node};
use ::shared::NodeKind;

// extraction.test.ts:5750, 6019
#[test]
fn pascal_unit_constants_include_default_value_signatures() {
    let result = extract("unit Test;\ninterface\nconst\n  MAX_RETRIES = 3;\n  APP_NAME = 'MyApp';\nimplementation\nend.");
    let file = node(&result, NodeKind::File, "Test.pas", 1, 7);
    for (name, line, sig) in [("MAX_RETRIES", 4, "= 3"), ("APP_NAME", 5, "= 'MyApp'")] {
        let constant = node(&result, NodeKind::Constant, name, line, line);
        assert_eq!(constant.name, name);
        assert_eq!(constant.signature.as_deref(), Some(sig));
        contains(&result, file, constant);
    }
}

// tree-sitter.ts:8985-9000, 9203-9212
#[test]
fn pascal_class_constant_is_contained_by_its_class() {
    let result = extract("unit Test;\ninterface\ntype\n  TFoo = class\n  const\n    Limit = 7;\n  end;\nimplementation\nend.");
    let class = node(&result, NodeKind::Class, "TFoo", 4, 7);
    let constant = node(&result, NodeKind::Constant, "TFoo::Limit", 6, 6);
    assert_eq!(constant.name, "Limit");
    assert_eq!(constant.signature.as_deref(), Some("= 7"));
    contains(&result, class, constant);
}
