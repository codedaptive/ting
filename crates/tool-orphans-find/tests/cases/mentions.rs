use tool_orphans_find::find_orphans;
use tool_orphans_model::OrphansError;
use tool_orphans_model::SearchHits;
use tool_orphans_model::TextHit;
use tool_orphans_model::test_support::FakeIo;
use tool_orphans_model::test_support::{file, node, FakeStore};
use tool_support::queries_shared::ChangeStatus;

fn hit(path: &str, line: u32, text: &str) -> TextHit { TextHit { path: path.into(), line, text: text.into() } }
fn hits(hits: Vec<TextHit>, truncated: bool, unread: usize) -> Result<SearchHits, String> { Ok(SearchHits { hits, truncated, unread }) }

#[test]
fn zut_mentions_exclude_own_span_by_line_and_deduplicate_and_sort() {
    let store = FakeStore { nodes: vec![node("a", "run", "function", "a.ts", 2, 4, "typescript")], ..Default::default() };
    let io = FakeIo::default();
    io.answers.borrow_mut().push_back(hits(vec![hit("z.ts", 5, "run"), hit("a.ts", 4, "run"), hit("b.ts", 1, "run run"), hit("b.ts", 1, "run"), hit("a.ts", 1, "run")], false, 2));
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &io).unwrap();
    let g = &report.guessed[0];
    assert_eq!(g.mention_count, 3); assert_eq!(report.search_unread, 2);
    assert_eq!(g.mentions.iter().map(|m| (m.path.as_str(), m.line)).collect::<Vec<_>>(), [("a.ts", 1), ("b.ts", 1), ("z.ts", 5)]);
}

#[test]
fn zut_mention_evidence_is_capped_but_full_distinct_count_is_kept() {
    let store = FakeStore { nodes: vec![node("a", "run", "function", "a.ts", 1, 1, "typescript")], ..Default::default() };
    let io = FakeIo::default();
    io.answers.borrow_mut().push_back(hits((1..=25).rev().map(|line| hit("z.ts", line, "run")).collect(), false, 0));
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &io).unwrap();
    let g = &report.guessed[0];
    assert_eq!(g.mention_count, 25); assert_eq!(g.mentions.len(), 20);
    assert_eq!(g.mentions[0].line, 1); assert_eq!(g.mentions[19].line, 20);
}

#[test]
fn zut_non_identifier_operator_is_not_searched() {
    let store = FakeStore { nodes: vec![node("a", "==", "function", "a.swift", 1, 1, "swift")], ..Default::default() };
    let io = FakeIo::default();
    let report = find_orphans(&store, &[file("a.swift", ChangeStatus::Added, &[])], &io).unwrap();
    assert_eq!(report.orphans[0].name, "=="); assert!(io.calls.borrow().is_empty());
}

#[test]
fn zut_truncated_batch_researches_unsettled_name_and_unread_is_maximum() {
    let store = FakeStore { nodes: vec![node("a", "alpha", "function", "a.ts", 1, 2, "typescript"), node("b", "beta", "function", "b.ts", 1, 2, "typescript")], ..Default::default() };
    let io = FakeIo::default();
    io.answers.borrow_mut().push_back(hits(vec![hit("outside.ts", 1, "alpha")], true, 3));
    io.answers.borrow_mut().push_back(hits(vec![hit("other.ts", 2, "beta")], false, 2));
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[]), file("b.ts", ChangeStatus::Added, &[])], &io).unwrap();
    assert_eq!(report.guessed.iter().map(|g| g.entry.name.as_str()).collect::<Vec<_>>(), ["alpha", "beta"]);
    assert_eq!(report.search_unread, 3); assert_eq!(io.calls.borrow().len(), 2);
}

#[test]
fn zut_truncated_name_alone_uses_own_span_bound_and_fails_if_unsettled() {
    let store = FakeStore { nodes: vec![node("a", "alpha", "function", "a.ts", 1, 3, "typescript")], ..Default::default() };
    let io = FakeIo::default();
    io.answers.borrow_mut().push_back(hits(vec![hit("a.ts", 1, "alpha")], true, 1));
    io.answers.borrow_mut().push_back(hits(vec![hit("a.ts", 1, "alpha")], true, 2));
    let err = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &io).unwrap_err();
    assert!(matches!(err, OrphansError::MentionSearchIncomplete(_)));
    assert_eq!(io.calls.borrow().last().unwrap().1, 10_003);
}

#[test]
fn zut_name_too_long_to_search_reports_exact_incomplete_message() {
    let store = FakeStore { nodes: vec![node("a", &"q".repeat(70_000), "function", "a.ts", 1, 1, "typescript")], ..Default::default() };
    let io = FakeIo::default();
    let err = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &io).unwrap_err();
    let OrphansError::MentionSearchIncomplete(message) = err else { panic!("expected an incomplete mention search") };
    let expected = if cfg!(windows) {
        "a name is too long to search for (70046 bytes of pattern, over 16384): \"qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq…\" cannot be checked for text mentions, so orphans will not call it orphaned"
    } else {
        "a name is too long to search for (70046 bytes of pattern, over 65536): \"qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq…\" cannot be checked for text mentions, so orphans will not call it orphaned"
    };
    assert_eq!(message, expected);
    assert!(io.calls.borrow().is_empty());
}
