use persistence_kit::StoragePredicate;

use super::id_eq::id_eq;
use super::layer_matches::layer_matches;
use super::OwnLayerKey;

pub(super) fn generation_pins_match(key: &OwnLayerKey, number: i64) -> StoragePredicate {
    let table = "registry_generation_pins";
    StoragePredicate::And(vec![layer_matches(table, key), id_eq(table, "generation", number)])
}
