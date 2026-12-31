// codechi:test zut
//! `reference_ids_in`: `unresolved_refs.id IN (...)` with each id as an integer, in input order, repeats kept.

#[cfg(test)]
mod unit {
    use persistence_kit::TypedValue::Int;
    use persistence_kit::{Column, StoragePredicate};

    use crate::database::writes::reference_ids_in::reference_ids_in;

    #[test]
    fn zut_reference_ids_in_binds_each_id_as_int_in_order() {
        match reference_ids_in(&[3, 1, 3]) {
            StoragePredicate::In(column, ids) => {
                assert_eq!(column, Column::new("unresolved_refs", "id"));
                assert_eq!(ids, vec![Int(3), Int(1), Int(3)]);
            }
            predicate => panic!("unexpected predicate: {predicate:?}"),
        }
    }
}
