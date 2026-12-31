use std::collections::BTreeMap;

use persistence_kit::{
    Column, OrderClause, OrderDirection, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use shared::{EdgeKind, ReferenceKind};

use super::projected_copy_rows::projected_copy_rows;
use crate::ReferenceKey;

struct Copies(TypedValue);

impl RowStore for Copies {
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "unresolved_refs");
        assert_eq!(columns, ["id", "from_node_id", "reference_name", "reference_kind", "line", "col", "copy_ordinal"]);
        assert!(matches!(predicate, Some(StoragePredicate::Gt(_, TypedValue::Int(3)))));
        assert_eq!(order.len(), 1);
        assert_eq!(order[0].column, Column::new(table, "id"));
        assert_eq!(order[0].direction, OrderDirection::Ascending);
        assert_eq!((limit, offset), (None, None));
        Ok(vec![StorageRow::from_pairs(vec![
            ("id", TypedValue::Int(4)),
            ("from_node_id", TypedValue::Text("a".into())),
            ("reference_name", TypedValue::Text("get".into())),
            ("reference_kind", TypedValue::Text("calls".into())),
            ("line", TypedValue::Int(7)),
            ("col", TypedValue::Int(8)),
            ("copy_ordinal", self.0.clone()),
        ])])
    }

    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        panic!("unexpected full-row query")
    }

    fn insert(&self, _: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn upsert(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &[String]) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn update(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        unreachable!()
    }
}

#[test]
fn projected_copy_rows_reads_only_the_key_id_and_valid_ordinal() {
    let predicate = StoragePredicate::Gt(Column::new("unresolved_refs", "id"), TypedValue::Int(3));
    let key = ReferenceKey {
        from_node_id: "a".into(),
        reference_name: "get".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 7,
        col: 8,
    };
    for (ordinal, expected) in [
        (TypedValue::Int(0), vec![(4, key.clone(), 0)]),
        (TypedValue::Int(2), vec![(4, key, 2)]),
        (TypedValue::Int(-1), vec![]),
        (TypedValue::Null, vec![]),
        (TypedValue::Text("0".into()), vec![]),
    ] {
        assert_eq!(projected_copy_rows(&Copies(ordinal.clone()), &predicate).unwrap(), expected, "{ordinal:?}");
    }
}
