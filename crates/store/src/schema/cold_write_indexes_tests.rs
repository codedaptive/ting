// codechi:test zit
use super::cold_write_indexes::COLD_WRITE_INDEXES;
use super::store_indices::store_indices;

#[test]
fn zut_cold_write_indexes_are_declared_once_and_not_unique() {
    let declared = store_indices();
    for (position, name) in COLD_WRITE_INDEXES.iter().enumerate() {
        let matches: Vec<_> = declared
            .iter()
            .filter(|index| index.name == *name)
            .collect();
        assert_eq!(matches.len(), 1, "{name}: declarations in store_indices");
        assert!(!matches[0].unique, "{name}: declared unique");
        assert!(
            !COLD_WRITE_INDEXES[position + 1..].contains(name),
            "{name}: named twice in the set"
        );
    }
}
