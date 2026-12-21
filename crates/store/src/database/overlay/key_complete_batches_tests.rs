// codechi:test zut
use super::key_complete_batches::key_complete_batches;
use crate::database::test_store::reference;

#[test]
fn cuts_only_after_complete_keys() {
    for (names, minimum, expected) in [
        ("abcd", 2, vec![2, 2]),
        ("abacde", 2, vec![3, 2, 1]),
        ("abacbcde", 2, vec![6, 2]),
        ("", 2, vec![]),
        ("abc", 4, vec![3]),
    ] {
        let rows: Vec<_> = names.chars().map(|name| reference("a", &name.to_string(), "a.ts")).collect();
        let lengths: Vec<_> = key_complete_batches(&rows, minimum).iter().map(|batch| batch.len()).collect();
        assert_eq!(lengths, expected, "{names}, minimum {minimum}");
    }
}
