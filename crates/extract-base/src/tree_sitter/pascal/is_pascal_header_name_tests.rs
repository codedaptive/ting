// codechi:test zit
use super::super::ExtractorContext;
use super::pascal_probe_tests_support::{with_broken_pascal, with_pascal};
use ::tree_sitter::Node;

/// The node at (`row`, `column`, a UTF-8 byte column); the walker's tree is UTF-16, so it is found through the layer.
fn at<'t>(ctx: &ExtractorContext, root: Node<'t>, row: usize, column: usize) -> Node<'t> {
    let byte = ctx.line_starts[row] + column;
    ctx.layer.descendant_for_byte_range(root, byte..byte).expect("a node at the point")
}

const HEADERS: &str = "unit Test;\ninterface\nimplementation\nprocedure TFoo.Bar;\nbegin\n  Work;\nend;\n  Class  Function \
                       TFoo.Make: Integer;\nbegin\nend;\nend.";

// tree-sitter.ts:9915-9919: on a tree with errors, a node whose line up to it is a header's keywords (any case, with
// `class`) is a header's name; a statement's is not.
#[test]
fn on_a_broken_tree_a_name_after_header_keywords_is_a_headers() {
    let source = HEADERS.replace("Work;", "X := ) ;");
    let answers = with_broken_pascal(&source, |ctx, root| {
        [at(ctx, root, 3, 10), at(ctx, root, 7, 18), at(ctx, root, 5, 2)].map(|node| ctx.is_pascal_header_name(node))
    });
    assert_eq!(answers, [true, true, false]);
}

// tree-sitter.ts:9916: on a clean tree nothing is a header's name.
#[test]
fn on_a_clean_tree_nothing_is_a_headers_name() {
    assert!(!with_pascal(HEADERS, |ctx, root| {
        let node = at(ctx, root, 3, 10);
        ctx.is_pascal_header_name(node)
    }));
}
