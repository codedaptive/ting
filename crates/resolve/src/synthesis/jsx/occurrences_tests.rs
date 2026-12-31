// codechi:test zut
use super::occurrences::occurrences;

fn all(src: &str, name: &str, from: usize, end: usize) -> Vec<usize> {
    occurrences(src, name, from, end).collect()
}

#[test]
fn every_match_from_the_start_before_the_end() {
    // 4fdda779 callback-synthesizer.ts:2386: `at !== -1 && at < end`.
    assert_eq!(all("a.Card.Card", "Card", 0, 11), [2, 7]);
    assert_eq!(all("a.Card.Card", "Card", 0, 7), [2]);
    assert_eq!(all("a.Card.Card", "Card", 3, 11), [7]);
}

#[test]
fn each_search_starts_past_the_last_match() {
    // 4fdda779 callback-synthesizer.ts:2386: `src.indexOf(name, at + name.length)`, so matches never overlap.
    assert_eq!(all("aaaa", "aa", 0, 4), [0, 2]);
}
