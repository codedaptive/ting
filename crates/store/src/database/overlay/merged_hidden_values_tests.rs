use ::shared::Language::{Javascript, Rust, Typescript};

use super::hidden_totals_tests::sample;
use super::merged_hidden_values::merged_hidden_values;

#[test]
fn values_follow_declaration_order_and_drop_empty_groups() {
    for (count, expected) in [
        (2, vec![(Typescript, 2), (Javascript, 1)]),
        (4, vec![(Typescript, 2), (Javascript, 1), (Rust, 1)]),
    ] {
        assert_eq!(merged_hidden_values(
            &[Typescript, Javascript, Rust],
            vec![(Rust, count), (Javascript, 1)],
            &sample().files,
            vec![(Typescript, 2)],
        ), expected);
    }
}
