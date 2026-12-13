//! Expected values are the fork's `pascalExtractor` hooks (dist `languages/pascal.js`) on the same sources parsed with
//! its `tree-sitter-pascal.wasm`.

use ::extract_base::tree_sitter::MetadataHooks;
use ::extract_base::tree_sitter::WalkSource;
use ::shared::Visibility;
use extract_pascal_walker::{pascal_grammar, PascalExtractor};

fn parse(source: &str) -> ::tree_sitter::Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&pascal_grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(!tree.root_node().has_error());
    tree
}

fn routines<'a>(node: ::tree_sitter::Node<'a>, out: &mut Vec<::tree_sitter::Node<'a>>) {
    if node.kind() == "declProc" {
        out.push(node);
    }
    for child in node.children(&mut node.walk()) {
        routines(child, out);
    }
}

fn all_routines(tree: &::tree_sitter::Tree) -> Vec<::tree_sitter::Node<'_>> {
    let mut out = Vec::new();
    routines(tree.root_node(), &mut out);
    out
}

const ROUTINES: &str = "unit U; interface procedure P(A: Integer); function F: TObj; function G(const X: string): System.TObject; implementation end.";

#[test]
fn signature_is_args_alone_return_alone_or_both() {
    let tree = parse(ROUTINES);
    let sigs: Vec<_> =
        all_routines(&tree).into_iter().map(|n| PascalExtractor.signature(n, &WalkSource::utf8(ROUTINES))).collect();
    assert_eq!(
        sigs,
        [
            Some("(A: Integer)".to_string()),
            Some(": TObj".to_string()),
            Some("(const X: string): System.TObject".to_string())
        ]
    );
}

#[test]
fn a_dotted_return_type_is_not_a_bare_name() {
    let tree = parse(ROUTINES);
    let types: Vec<_> =
        all_routines(&tree).into_iter().map(|n| PascalExtractor.return_type(n, &WalkSource::utf8(ROUTINES))).collect();
    assert_eq!(types, [None, Some("TObj".to_string()), None]);
}

#[test]
fn return_type_trims_javascript_whitespace_only() {
    let source = "unit U; interface function F: TObj; implementation end.";
    let tree = parse(source);
    let f = all_routines(&tree)[0];
    for (written, expected) in [("1Obj", None), ("_Obj", Some("_Obj")), ("T-oj", None)] {
        let text = source.replacen("TObj", written, 1);
        assert_eq!(PascalExtractor.return_type(f, &WalkSource::utf8(&text)).as_deref(), expected);
    }
    // U+FEFF is JavaScript whitespace, so `.trim()` drops it (3 UTF-8 bytes + `X` fill TObj's 4).
    let bom = source.replacen("TObj", "\u{feff}X", 1);
    assert_eq!(PascalExtractor.return_type(f, &WalkSource::utf8(&bom)).as_deref(), Some("X"));
    // U+0085 is not JavaScript whitespace: it stays and fails the identifier test.
    let nel = source.replacen("TObj", "\u{85}TO", 1);
    assert_eq!(PascalExtractor.return_type(f, &WalkSource::utf8(&nel)), None);
    // JavaScript's `\w` without the `u` flag is ASCII: a non-ASCII letter fails it.
    let accented = source.replacen("TObj", "T\u{e9}O", 1);
    assert_eq!(PascalExtractor.return_type(f, &WalkSource::utf8(&accented)), None);
}

#[test]
fn strict_sections_and_sections_without_a_keyword() {
    let strict = "unit U; interface type T = class strict private procedure A; strict protected procedure B; end; implementation end.";
    let tree = parse(strict);
    let vis: Vec<_> = all_routines(&tree).into_iter().map(|n| PascalExtractor.visibility(n)).collect();
    assert_eq!(vis, [Some(Visibility::Private), Some(Visibility::Protected)]);
    let bare = "unit U; interface type T = class procedure Bare; private procedure Late; end; implementation end.";
    let tree = parse(bare);
    let vis: Vec<_> = all_routines(&tree).into_iter().map(|n| PascalExtractor.visibility(n)).collect();
    assert_eq!(vis, [None, Some(Visibility::Private)]);
}

#[test]
fn routines_outside_a_class_are_not_static_and_have_no_visibility() {
    let tree = parse(ROUTINES);
    let p = all_routines(&tree)[0];
    assert_eq!(PascalExtractor.is_static(p), Some(false));
    assert_eq!(PascalExtractor.visibility(p), None);
    assert!(!PascalExtractor.is_const(p));
}
