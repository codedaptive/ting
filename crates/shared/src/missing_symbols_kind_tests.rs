// codechi:test zut
use super::MissingSymbols;

#[test]
fn variants_are_distinct_and_copy_preserves_value() {
    use MissingSymbols::{NeedsReindex, ParseErrors};
    assert_ne!(NeedsReindex, ParseErrors);
    for original in [NeedsReindex, ParseErrors] {
        let copy = original;
        assert_eq!(copy, original);
    }
}
