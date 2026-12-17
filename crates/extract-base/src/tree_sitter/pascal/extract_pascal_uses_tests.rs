// codechi:test zut
use super::pascal_test_extractor_tests_support::{contains, extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

// extraction.test.ts:5608, 5618
#[test]
fn pascal_uses_emit_imports_and_file_references_per_unit() {
    let result = extract("unit Test;\ninterface\nuses\n  System.SysUtils,\n  System.Classes;\nimplementation\nend.");
    let file = node(&result, NodeKind::File, "Test.pas", 1, 7);
    for (name, line) in [("System.SysUtils", 4), ("System.Classes", 5)] {
        let import = node(&result, NodeKind::Import, name, line, line);
        assert_eq!(import.name, name);
        assert_eq!(import.signature.as_deref(), Some("uses\n  System.SysUtils,\n  System.Classes;"));
        contains(&result, file, import);
        reference(&result, file, name, EdgeKind::Imports, line);
    }
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Import).count(), 2);
}
