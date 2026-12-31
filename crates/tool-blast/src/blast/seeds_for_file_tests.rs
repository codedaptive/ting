// codechi:test rit
use super::seeds_for_file::seeds_for_file;
use crate::test_support::{changed, node, FakeStore};
use tool_support::queries_shared::{ChangedFile, Hunk, HunkLine, LineRange};

fn store() -> FakeStore {
    FakeStore {
        nodes: vec![
            node("file", "a.rs", "file", "L1-L9"),
            node("outer", "a.rs", "class", "L1-L9"),
            node("inner", "a.rs", "method", "L3-L5"),
        ],
        ..Default::default()
    }
}
fn file(range: LineRange, hunk: Option<Hunk>) -> ChangedFile {
    let mut f = changed("a.rs");
    f.ranges.push(range);
    f.hunks.extend(hunk);
    f
}
fn r(start: u32, end: u32, deletion: bool) -> LineRange {
    LineRange {
        start,
        end,
        deletion,
    }
}
fn seeds(s: &FakeStore, f: &ChangedFile) -> (Vec<String>, bool) {
    let got = seeds_for_file(s, f).unwrap();
    (got.symbols.into_iter().map(|n| n.id).collect(), got.file)
}

#[test]
fn a_file_with_no_ranges_seeds_the_file_alone() {
    assert_eq!(seeds(&store(), &changed("a.rs")), (vec![], true));
}

#[test]
fn a_deletion_belongs_to_the_innermost_symbol_spanning_its_gap() {
    assert_eq!(
        seeds(&store(), &file(r(5, 5, true), None)),
        (vec!["outer".to_string()], false)
    );
}

#[test]
fn ranges_are_owned_over_their_segments() {
    let mut s = store();
    s.nodes.retain(|n| n.id != "outer");
    assert_eq!(
        seeds(&s, &file(r(2, 4, false), None)),
        (vec!["inner".to_string()], true)
    );
}

#[test]
fn a_hunk_whose_bounds_differ_from_its_range_is_not_read() {
    let mut s = store();
    s.nodes.retain(|n| n.id != "outer");
    let blank = HunkLine {
        n: Some(2),
        sign: '+',
        text: " ".into(),
    };
    let wider = Hunk {
        range: r(2, 4, false),
        lines: vec![blank],
        dropped: 0,
        shape: None,
    };
    // Read, the hunk would set line 2 aside and leave only `inner`; unread, line 2 is code outside every symbol.
    assert_eq!(
        seeds(&s, &file(r(2, 3, false), Some(wider))),
        (vec!["inner".to_string()], true)
    );
}

#[test]
fn an_ownerless_deletion_with_an_unmatched_hunk_seeds_the_file() {
    let mut s = store();
    s.nodes.retain(|n| n.id != "outer");
    let blank = HunkLine {
        n: None,
        sign: '-',
        text: " ".into(),
    };
    let wider = Hunk {
        range: r(6, 7, true),
        lines: vec![blank],
        dropped: 0,
        shape: None,
    };
    assert_eq!(seeds(&s, &file(r(6, 6, true), Some(wider))), (vec![], true));
}
