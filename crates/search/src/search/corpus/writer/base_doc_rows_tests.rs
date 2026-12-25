// codechi:test zut
use super::base_doc_rows::base_doc_rows;
use crate::search::corpus::corpus_test_support::tokens;

#[test]
fn zut_base_doc_rows_sort_and_total_tokens_or_reject_duplicate_ids() {
    for (id, expected) in [
        ("a", Ok((vec![("a", "z.ts", 1), ("z", "a.ts", 2)], 3))),
        (
            "z",
            Err("search sidecar: rebuild: duplicate node id z".into()),
        ),
    ] {
        let docs = [
            ("z", "a.ts", tokens("one two")),
            (id, "z.ts", tokens("three")),
        ];
        assert_eq!(base_doc_rows(&docs, &mut || {}), expected, "{id}");
    }
    let ids: Vec<_> = (0..2_001).map(|id| id.to_string()).collect();
    let docs: Vec<_> = ids.iter().map(|id| (id.as_str(), "a.ts", vec![])).collect();
    let mut pulses = 0;
    base_doc_rows(&docs, &mut || pulses += 1).unwrap();
    assert_eq!(pulses, 2);
}
