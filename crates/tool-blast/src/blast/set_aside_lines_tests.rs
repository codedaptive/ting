// codechi:test rit
use super::set_aside_lines::set_aside_lines;
use tool_support::queries_shared::{Hunk, HunkLine, HunkShape, LineRange};

fn range(start: u32, end: u32) -> LineRange {
    LineRange {
        start,
        end,
        deletion: false,
    }
}
fn line(n: Option<u32>, sign: char, text: &str) -> HunkLine {
    HunkLine {
        n,
        sign,
        text: text.into(),
    }
}
fn shaped(r: LineRange, removed: u32, blank_added: Vec<u32>) -> Hunk {
    Hunk {
        range: r,
        lines: vec![],
        dropped: 0,
        shape: Some(HunkShape {
            removed,
            blank_added,
            removed_all_blank: false,
        }),
    }
}
fn aside(hunk: Option<&Hunk>, r: LineRange) -> Vec<u32> {
    set_aside_lines(hunk, &r).into_iter().collect()
}

#[test]
fn counted_blank_lines_inside_the_range_are_set_aside() {
    let r = range(2, 4);
    assert_eq!(aside(Some(&shaped(r, 0, vec![2, 9])), r), [2]);
}

#[test]
fn a_counted_hunk_that_removed_lines_sets_nothing_aside() {
    let r = range(2, 4);
    assert!(aside(Some(&shaped(r, 1, vec![2])), r).is_empty());
}

#[test]
fn hand_built_blank_added_lines_are_set_aside_without_removals() {
    let r = range(2, 4);
    let h = Hunk {
        range: r,
        lines: vec![line(Some(2), '+', "\t"), line(Some(3), '+', "x")],
        dropped: 0,
        shape: None,
    };
    assert_eq!(aside(Some(&h), r), [2]);
}

#[test]
fn hand_built_hunk_with_a_removal_sets_nothing_aside() {
    let r = range(2, 4);
    let h = Hunk {
        range: r,
        lines: vec![line(None, '-', "y"), line(Some(2), '+', "")],
        dropped: 0,
        shape: None,
    };
    assert!(aside(Some(&h), r).is_empty());
}

#[test]
fn no_hunk_sets_nothing_aside() {
    assert!(aside(None, range(2, 4)).is_empty());
}

#[test]
fn a_range_of_only_set_aside_lines_counts_them_all() {
    let r = range(2, 3);
    assert!(aside(Some(&shaped(r, 0, vec![2, 3])), r).is_empty());
}
