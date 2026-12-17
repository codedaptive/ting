// codechi:test zit
use super::chain_ends::chain_ends;

// The repetitions of 4fdda779 name-matcher.ts:14064-14066: `PART*` may stop before any step, `PART+` after the
// first. The step here takes one `a`.
fn one_a(text: &str, k: usize) -> Option<usize> {
    (text.as_bytes().get(k) == Some(&b'a')).then_some(k + 1)
}

#[test]
fn zero_or_more_stops_before_every_step() {
    assert_eq!(chain_ends("aaab", 0, 0, one_a), vec![0, 1, 2, 3]);
}

#[test]
fn one_or_more_needs_the_first_step() {
    assert_eq!(chain_ends("aaab", 0, 1, one_a), vec![1, 2, 3]);
    assert_eq!(chain_ends("bab", 0, 1, one_a), Vec::<usize>::new());
}

#[test]
fn a_step_that_does_not_advance_ends_the_chain() {
    assert_eq!(chain_ends("aa", 0, 0, |_, k| Some(k)), vec![0]);
}
