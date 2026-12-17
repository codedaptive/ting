// codechi:test zit
// The first named child of a kind, as dart.ts's `namedChildren.find` (fork 4fdda779).
use super::dart_child::dart_child;
use super::parse_dart::{first_of_kind, parse};

#[test]
fn zut_finds_the_first_named_child_of_the_kind() {
    let source = "import 'a.dart' as a;";
    let tree = parse(source);
    let spec = first_of_kind(tree.root_node(), "import_specification");
    let uri = dart_child(spec, "configurable_uri").unwrap();
    assert_eq!(&source[uri.byte_range()], "'a.dart'");
}

#[test]
fn zut_a_kind_no_named_child_has_gives_none() {
    let tree = parse("import 'a.dart';");
    assert!(dart_child(first_of_kind(tree.root_node(), "import_specification"), "class_body").is_none());
}
