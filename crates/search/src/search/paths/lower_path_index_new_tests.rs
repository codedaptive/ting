// codechi:test zit
//! `LowerPathIndex::new`: the fork's `lowerToOriginal` map.

use super::lower_path_index::LowerPathIndex;
use super::pin_state_fixture::paths;

#[test]
fn keys_paths_by_their_lowercased_form_in_insertion_order() {
    let index = LowerPathIndex::new(&paths(&["src/App.ts", "lib/b.rs"]));
    assert_eq!(
        index.entries,
        [
            ("src/app.ts".to_string(), "src/App.ts".to_string()),
            ("lib/b.rs".to_string(), "lib/b.rs".to_string())
        ]
    );
    assert_eq!(index.by_lower["lib/b.rs"], 1);
}

#[test]
fn a_case_colliding_path_keeps_the_first_place_and_the_last_spelling() {
    let index = LowerPathIndex::new(&paths(&["A.ts", "x.ts", "a.TS"]));
    assert_eq!(index.entries.len(), 2);
    assert_eq!(index.entries[0], ("a.ts".to_string(), "a.TS".to_string()));
    assert_eq!(index.by_lower["a.ts"], 0);
}
