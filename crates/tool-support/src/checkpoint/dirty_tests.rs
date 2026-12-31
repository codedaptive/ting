// codechi:test zut
use super::Dirty;

#[test]
fn clean_and_changed_trees_are_told_apart_and_survive_a_clone() {
    let hash =
        || Dirty::Hash("d454b28f6ed64468904d35027448f6c0f4fb12a9fa20c7bd0b3f1b9c7af068cf".into());
    assert_ne!(Dirty::None, hash());
    assert_ne!(hash(), Dirty::Hash("0".repeat(64)));
    assert_eq!(hash().clone(), hash());
    assert_eq!(Dirty::None.clone(), Dirty::None);
}
