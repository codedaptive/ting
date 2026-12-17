// codechi:test zit
//! `BULK_WINDOW_INDEXES`: each name is one declared, non-unique store index, and none repeats.

use super::bulk_window_indexes::BULK_WINDOW_INDEXES;
use super::store_indices::store_indices;

#[test]
fn zut_bulk_window_indexes_are_declared_once_and_not_unique() {
    let declared = store_indices();
    for (position, name) in BULK_WINDOW_INDEXES.iter().enumerate() {
        let matches: Vec<_> = declared
            .iter()
            .filter(|index| index.name == *name)
            .collect();
        assert_eq!(matches.len(), 1, "{name}: declarations in store_indices");
        assert!(!matches[0].unique, "{name}: declared unique");
        assert!(
            !BULK_WINDOW_INDEXES[position + 1..].contains(name),
            "{name}: named twice in the set"
        );
    }
}
