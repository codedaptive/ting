use tool_protocol::ProjectHandle;
use tool_blast_seeds::seeds_for_file;
use project_fake::node;
use project_fake::FakeProject;
use graph_api::StoreBatch;
use tool_support_edges::store_over;
use tool_support_diff::{ChangeStatus, ChangedFile, Hunk, HunkLine, LineRange};

fn file(range: LineRange, hunk: Option<Hunk>) -> ChangedFile {
    ChangedFile {
        path: "a.rs".into(),
        status: ChangeStatus::Modified,
        old_path: None,
        ranges: vec![range],
        hunks: hunk.into_iter().collect(),
        ranges_unread: false,
    }
}
fn r(start: u32, end: u32, deletion: bool) -> LineRange {
    LineRange { start, end, deletion }
}
fn seeds(f: &ChangedFile) -> (Vec<String>, bool) {
    let mut inner = node("inner", "inner", "method", "rust", "a.rs", 3);
    inner.end_line = 5;
    let project = FakeProject::with_rows("/blast-mismatched-hunk", &StoreBatch { nodes: &[inner], edges: &[], ..Default::default() }).unwrap();
    let reader = project;
    let got = seeds_for_file(&store_over(reader.graph()), f).unwrap();
    (got.symbols.into_iter().map(|n| n.id).collect(), got.file)
}

#[test]
fn a_hunk_whose_bounds_differ_from_its_range_is_not_read() {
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
        seeds(&file(r(2, 3, false), Some(wider))),
        (vec!["inner".to_string()], true)
    );
}

#[test]
fn an_ownerless_deletion_with_an_unmatched_hunk_seeds_the_file() {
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
    assert_eq!(seeds(&file(r(6, 6, true), Some(wider))), (vec![], true));
}

#[test]
fn ranges_split_at_symbol_boundaries_and_repeated_owners_keep_their_first_place() {
    let mut outer = node("outer", "outer", "class", "rust", "a.rs", 1);
    outer.end_line = 8;
    let mut method = node("method", "method", "method", "rust", "a.rs", 1);
    method.end_line = 3;
    let repo = FakeProject::with_rows("/blast-segments", &StoreBatch { nodes: &[outer, method], edges: &[], ..Default::default() }).unwrap();
    let reader = repo;
    let mut diff = file(r(1, 9, false), None);
    diff.ranges.push(r(1, 2, false));
    let got = seeds_for_file(&store_over(reader.graph()), &diff).unwrap();
    let ids: Vec<_> = got.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["method", "outer"]);
    assert!(got.file);
}

#[test]
fn a_rename_needs_no_symbol_read_but_a_changed_range_propagates_failure() {
    let reads = project_fake::Observed { fail_file: true, ..Default::default() };
    let mut diff = file(r(1, 1, false), None);
    assert!(matches!(seeds_for_file(&store_over(&reads), &diff),
        Err(graph_api::GraphError::Backend(message)) if message == "file-error"));
    diff.ranges.clear();
    let seeds = seeds_for_file(&store_over(&reads), &diff).unwrap();
    assert!(seeds.file && seeds.symbols.is_empty());
}
