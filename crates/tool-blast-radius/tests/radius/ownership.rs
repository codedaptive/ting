use super::*;

#[test]
fn innermost_symbol_alone_owns_a_nested_line() {
    assert_eq!(
        seeds(&store(), with_hunk(range(4, 4, false), vec![], None, 0)),
        ["inner"]
    );
}
#[test]
fn equal_innermost_spans_are_both_kept() {
    let mut s = store();
    // The store returns this overlapping node but its span is not in the index notation.
    s.nodes.push(node("invalid", "src/a.rs", "method", "3-5"));
    s.nodes.push(node("twin", "src/a.rs", "method", "L3-L5"));
    assert_eq!(
        seeds(&s, with_hunk(range(4, 4, false), vec![], None, 0)),
        ["inner", "twin"]
    );
}
#[test]
fn comment_outside_every_symbol_seeds_the_file() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(range(2, 2, false), vec![line(Some(2), '+', "// comment")], None, 0)
        ),
        ["file"]
    );
}
#[test]
fn added_blank_separator_is_set_aside_when_nothing_removed() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(
                range(2, 3, false),
                vec![line(Some(2), '+', " "), line(Some(3), '+', "fn x")],
                None,
                0
            )
        ),
        ["inner"]
    );
}
#[test]
fn blank_separator_counts_when_hunk_removed_something() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(
                range(2, 3, false),
                vec![
                    line(None, '-', "old"),
                    line(Some(2), '+', " "),
                    line(Some(3), '+', "fn x")
                ],
                None,
                0
            )
        ),
        ["inner", "file"]
    );
}
#[test]
fn all_aside_lines_count_instead_of_disappearing() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    assert_eq!(
        seeds(
            &s,
            with_hunk(range(2, 2, false), vec![line(Some(2), '+', " ")], None, 0)
        ),
        ["file"]
    );
}
#[test]
fn counted_shape_sets_aside_dropped_blank_lines() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == "file" || n.id == "inner");
    let shape = HunkShape {
        removed: 0,
        blank_added: vec![2],
        removed_all_blank: false,
    };
    assert_eq!(
        seeds(&s, with_hunk(range(2, 3, false), vec![], Some(shape), 2)),
        ["inner"]
    );
}
