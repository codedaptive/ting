// codechi:test zut
//! `is_distinctive_identifier`: the fork's `__tests__/context-ranking.test.ts` (isDistinctiveIdentifier).

use crate::search::scoring::is_distinctive_identifier;

#[test]
fn plain_dictionary_words_are_not_distinctive() {
    for word in ["flat", "object", "screen", "standing", "capture", ""] {
        assert!(!is_distinctive_identifier(word), "{word}");
    }
}

#[test]
fn leading_capital_only_words_are_not_distinctive() {
    assert!(!is_distinctive_identifier("Screen"));
    assert!(!is_distinctive_identifier("Zustand"));
    assert!(!is_distinctive_identifier("Écran"));
}

#[test]
fn camel_pascal_snake_acronyms_and_digits_are_distinctive() {
    for word in ["setLastEmail", "OrgUserStore", "user_store", "REST", "v2"] {
        assert!(is_distinctive_identifier(word), "{word}");
    }
}
