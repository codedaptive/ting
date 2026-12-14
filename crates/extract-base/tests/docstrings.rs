use extract_base::tree_sitter::WalkerOptions;
use extract_base::tree_sitter::{parse_source, ParseEncoding, WalkSource};
use extract_base::tree_sitter::filtered_docstring;

#[test]
fn independent_filters_climb_export_wrappers_before_selecting_comments() {
    let source = "const n = '😀'; // trailing\n// banner\n\n// prose\n//go:embed file\nexport function f() {}";
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&kernel::langs::grammar_for("typescript").unwrap())
        .unwrap();
    for encoding in [ParseEncoding::Utf8, ParseEncoding::Utf16] {
        let (tree, layer) = parse_source(&mut parser, source, encoding).unwrap();
        let root = tree.root_node();
        let export = root.named_child(root.named_child_count() - 1).unwrap();
        let function = export.child_by_field_name("declaration").unwrap();
        for (trailing, detached, directives, expected) in [
            (true, false, false, "banner\nprose\ngo:embed file"),
            (false, true, false, "prose\ngo:embed file"),
            (false, false, true, "trailing\nbanner\nprose"),
            (true, true, true, "prose"),
        ] {
            let options = WalkerOptions {
                docstring_skips_trailing_comments: trailing,
                docstring_skips_detached_comments: detached,
                docstring_skips_directives: directives,
                ..Default::default()
            };
            let text = WalkSource {
                text: source,
                layer: &layer,
            };
            assert_eq!(filtered_docstring(function, &text, &options).as_deref(), Some(expected));
        }
    }
}
