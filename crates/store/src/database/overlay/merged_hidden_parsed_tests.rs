use ::shared::Language::{Javascript, Rust, Typescript};

use super::hidden_totals_tests::sample;
use super::merged_hidden_parsed::merged_hidden_parsed;

#[test]
fn parsed_applies_signed_credit_and_sorts_by_text() {
    for (count, expected) in [
        (4, vec![(Javascript, 1, 1), (Typescript, 2, 1)]),
        (5, vec![(Javascript, 1, 1), (Rust, 1, 0), (Typescript, 2, 1)]),
    ] {
        assert_eq!(merged_hidden_parsed(
            vec![(Typescript, 2, 1), (Rust, count, 0)],
            &sample(),
            vec![(Javascript, 1, 0)],
        ), expected);
    }
}
