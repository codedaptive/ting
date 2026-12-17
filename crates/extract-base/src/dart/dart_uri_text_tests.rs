// codechi:test zit
// Fork 4fdda779 languages/dart.ts:513-517: a directive's URI without its quotes.
use super::dart_uri_text::dart_uri_text;
use super::parse_dart::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

#[test]
fn zut_single_and_double_quotes_are_removed() {
    for (source, expected) in [("part 'x.g.dart';", "x.g.dart"), ("part \"core/a.dart\";", "core/a.dart")] {
        let tree = parse(source);
        assert_eq!(dart_uri_text(Some(first_of_kind(tree.root_node(), "uri")), &WalkSource::utf8(source)), expected);
    }
}

#[test]
fn zut_no_uri_is_empty() {
    assert_eq!(dart_uri_text(None, &WalkSource::utf8("")), "");
}
