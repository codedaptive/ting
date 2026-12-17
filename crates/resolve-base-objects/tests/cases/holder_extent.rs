//! `holder_extent`: a holder's own columns, comments blanked, and string contents blanked in its code.

use resolve_base_objects::holder_extent;
use resolve_context_memory::context_of;
use shared_model::fixtures::node;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

fn holder(file: &str, (start_line, start_column): (u32, u32), (end_line, end_column): (u32, u32)) -> Node {
    let mut n = node("App", NodeKind::Constant, "App", "App", file, Language::Javascript, start_line);
    (n.end_line, n.start_column, n.end_column) = (end_line, start_column, end_column);
    n
}

#[test]
fn zut_holder_extent_reads_the_holder_columns() {
    let mut ctx = context_of(Vec::new());
    ctx.add_file("a.js", "x; const App = { a: 'b', // c\n  d: 1 }; y\n");
    let read = |n: &Node| holder_extent(n, &ctx).map(|(lines, extent, code)| (lines.len(), extent, code));
    for (n, expected) in [
        (
            holder("a.js", (1, 9), (2, 8)),
            Some((3, "App = { a: 'b',     \n  d: 1 }", "App = { a: ' ',     \n  d: 1 }")),
        ),
        (holder("a.js", (2, 2), (2, 6)), Some((3, "d: 1", "d: 1"))),
        (holder("a.js", (5, 0), (6, 1)), None),
        (holder("b.js", (1, 0), (1, 1)), None),
    ] {
        let expected = expected.map(|(len, extent, code)| (len, extent.to_owned(), code.to_owned()));
        assert_eq!(read(&n), expected, "{}:{}", n.file_path, n.start_line);
    }
}
