use super::{extract_tree_sitter, DartExtractor};
#[test]
fn imports_and_parts_link_their_uris_but_part_of_does_not() {
    let result = extract_tree_sitter("api.dart", "import 'package:http/http.dart' as http;", &DartExtractor);
    let import = result.nodes.iter().find(|n| n.kind.as_str() == "import").unwrap();
    assert_eq!(import.name, "package:http/http.dart");
    assert!(import.signature.as_deref().unwrap().contains("as http"));

    let result = extract_tree_sitter(
        "lib/src/framework.dart",
        "part 'core/element.dart';\npart \"core/container.dart\";\n",
        &DartExtractor,
    );
    let mut imports: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind.as_str() == "import")
        .map(|n| (n.name.as_str(), n.signature.as_deref()))
        .collect();
    imports.sort();
    assert_eq!(
        imports,
        [
            ("core/container.dart", Some("part \"core/container.dart\";")),
            ("core/element.dart", Some("part 'core/element.dart';"))
        ]
    );

    let result = extract_tree_sitter(
        "lib/src/core/element.dart",
        "part of '../framework.dart';\n\nclass Element {}\n",
        &DartExtractor,
    );
    assert!(!result.nodes.iter().any(|n| n.kind.as_str() == "import"));
    assert!(!result
        .unresolved_references
        .iter()
        .any(|r| r.reference_kind.as_str() == "imports"));
}

#[test]
fn zit_export_directive_mints_an_import_and_unresolved_uri() {
    let result = extract_tree_sitter(
        "packages/riverpod/lib/riverpod.dart",
        "export 'src/core/foundation.dart';\n",
        &DartExtractor,
    );
    assert!(result
        .nodes
        .iter()
        .any(|n| n.kind.as_str() == "import" && n.name == "src/core/foundation.dart"));
    assert!(result
        .unresolved_references
        .iter()
        .any(|r| r.reference_kind.as_str() == "imports" && r.reference_name == "src/core/foundation.dart"));
}
