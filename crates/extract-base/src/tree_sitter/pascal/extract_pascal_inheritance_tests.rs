// codechi:test zut
use super::pascal_test_extractor_tests_support::{extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

// extraction.test.ts:5640, 5651
#[test]
fn pascal_first_ancestor_extends_and_later_ancestors_implement() {
    let result = extract("unit Test;\ninterface\ntype\n  TService = class(TInterfacedObject, ILogger)\n  end;\nimplementation\nend.");
    let class = node(&result, NodeKind::Class, "TService", 4, 5);
    reference(&result, class, "TInterfacedObject", EdgeKind::Extends, 4);
    reference(&result, class, "ILogger", EdgeKind::Implements, 4);
}
