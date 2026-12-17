// codechi:test zit
// Fork 4fdda779 languages/dart.ts:751-787: the URI of an import, export or part, the directive as signature.
use super::extract_dart_import::extract_dart_import;
use super::parse_dart::{first_of_kind, parse};
use crate::tree_sitter::ImportHookOutcome;
use crate::tree_sitter::WalkSource;

fn outcome(source: &str, kind: &str) -> Option<(String, String)> {
    let tree = parse(source);
    match extract_dart_import(first_of_kind(tree.root_node(), kind), &WalkSource::utf8(source)) {
        ImportHookOutcome::Handled(info) => {
            assert!(!info.handled_refs);
            Some((info.module_name, info.signature))
        }
        ImportHookOutcome::Declined => None,
        ImportHookOutcome::Absent => panic!("the Dart hook is never absent"),
    }
}

#[test]
fn zut_an_aliased_import_keeps_its_uri_and_whole_directive() {
    let expected = ("package:http/http.dart".to_string(), "import 'package:http/http.dart' as http;".to_string());
    assert_eq!(outcome("import 'package:http/http.dart' as http;", "import_or_export"), Some(expected));
}

#[test]
fn zut_an_export_names_its_uri() {
    let found = outcome("export 'src/core/foundation.dart';\n", "import_or_export").unwrap();
    assert_eq!(found, ("src/core/foundation.dart".to_string(), "export 'src/core/foundation.dart';".to_string()));
}

#[test]
fn zut_a_part_names_its_uri() {
    let found = outcome("part 'core/element.dart';\n", "part_directive").unwrap();
    assert_eq!(found, ("core/element.dart".to_string(), "part 'core/element.dart';".to_string()));
}

#[test]
fn zut_an_empty_uri_is_declined() {
    assert_eq!(outcome("import '';\n", "import_or_export"), None);
}
