// codechi:test zut
use super::corpus_test_support::tokens;
use super::postings_rows::postings_rows;

#[test]
fn zut_postings_rows_sort_frequencies_and_lengths_and_pulse_per_thousand() {
    let docs = [
        ("z", "a.ts", tokens("two one two")),
        ("b", "b.ts", vec![]),
        ("a", "c.ts", tokens("two")),
    ];
    let mut pulses = 0;
    let (postings, lengths) = postings_rows(&docs, &mut || pulses += 1);
    assert_eq!(
        postings,
        [("one", "z", 1), ("two", "a", 1), ("two", "z", 2)]
    );
    assert_eq!(lengths, [("a", 1), ("b", 0), ("z", 3)]);
    assert_eq!(pulses, 0);
    postings_rows(&vec![("id", "a.ts", vec![]); 2_001], &mut || pulses += 1);
    assert_eq!(pulses, 2);
}
