use persistence_kit::StoragePredicate;

use super::id_eq::id_eq;
use super::LeaseHolder;

pub(super) fn holder_matches(holder: &LeaseHolder) -> StoragePredicate {
    let table = "registry_leases";
    StoragePredicate::And(vec![
        id_eq(table, "pid", i64::from(holder.pid)), id_eq(table, "started_at", holder.started_at),
    ])
}
