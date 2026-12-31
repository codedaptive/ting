// codechi:test zit
//! `max_node_row_id`: the query it sends and how it reads the reply, against a recording double of `RowStore`.

use std::collections::BTreeMap;
use std::sync::Mutex;

use persistence_kit::{
    Column, OrderClause, OrderDirection, RowHandle, RowStore, StorageError, StoragePredicate, StorageResult,
    StorageRow, TypedValue,
};

use super::max_node_row_id::max_node_row_id;
use crate::database::base::store_error::StoreError;

/// One `query_projected` call as the double saw it.
#[derive(Debug, PartialEq)]
struct Call {
    table: String,
    columns: Vec<String>,
    has_predicate: bool,
    order: Vec<(Column, OrderDirection)>,
    limit: Option<usize>,
    offset: Option<usize>,
}

/// A `RowStore` whose `query_projected` records each call and answers with the reply it was built with. No other
/// method may be called.
struct TopRows {
    reply: StorageResult<Vec<StorageRow>>,
    calls: Mutex<Vec<Call>>,
}

impl TopRows {
    fn answering(reply: StorageResult<Vec<StorageRow>>) -> Self {
        TopRows { reply, calls: Mutex::new(Vec::new()) }
    }

    fn top_row(values: Vec<(&str, TypedValue)>) -> Self {
        Self::answering(Ok(vec![StorageRow::from_pairs(values)]))
    }
}

impl RowStore for TopRows {
    fn insert(&self, _: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        panic!("max_node_row_id must not insert")
    }

    fn upsert(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &[String]) -> StorageResult<RowHandle> {
        panic!("max_node_row_id must not upsert")
    }

    fn update(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &StoragePredicate) -> StorageResult<usize> {
        panic!("max_node_row_id must not update")
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        panic!("max_node_row_id must not delete")
    }

    fn query(
        &self,
        _: &str,
        _: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        panic!("max_node_row_id must read through query_projected")
    }

    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.calls.lock().unwrap().push(Call {
            table: table.to_string(),
            columns: columns.iter().map(|c| c.to_string()).collect(),
            has_predicate: predicate.is_some(),
            order: order_by.iter().map(|o| (o.column.clone(), o.direction)).collect(),
            limit,
            offset,
        });
        self.reply.clone()
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        panic!("max_node_row_id must not count")
    }
}

#[test]
fn zut_it_asks_for_the_one_top_row_id_by_row_id_descending() {
    let rows = TopRows::top_row(vec![("row_id", TypedValue::Int(9))]);
    max_node_row_id(&rows).unwrap();
    let expected = Call {
        table: "nodes".to_string(),
        columns: vec!["row_id".to_string()],
        has_predicate: false,
        order: vec![(Column::new("nodes", "row_id"), OrderDirection::Descending)],
        limit: Some(1),
        offset: None,
    };
    assert_eq!(*rows.calls.lock().unwrap(), vec![expected]);
}

#[test]
fn zut_a_top_row_id_of_nine_gives_nine() {
    let rows = TopRows::top_row(vec![("row_id", TypedValue::Int(9))]);
    assert_eq!(max_node_row_id(&rows).unwrap(), 9);
}

#[test]
fn zut_no_rows_give_zero() {
    let rows = TopRows::answering(Ok(Vec::new()));
    assert_eq!(max_node_row_id(&rows).unwrap(), 0);
}

#[test]
fn zut_a_null_top_row_id_gives_zero() {
    let rows = TopRows::top_row(vec![("row_id", TypedValue::Null)]);
    assert_eq!(max_node_row_id(&rows).unwrap(), 0);
}

#[test]
fn zut_a_top_row_without_a_row_id_gives_zero() {
    let rows = TopRows::top_row(vec![("id", TypedValue::Text("a".into()))]);
    assert_eq!(max_node_row_id(&rows).unwrap(), 0);
}

#[test]
fn zut_a_storage_error_comes_back_as_a_kit_error() {
    let failure = StorageError::BackendError { underlying: "disk gone".into() };
    let rows = TopRows::answering(Err(failure.clone()));
    assert!(matches!(max_node_row_id(&rows), Err(StoreError::Kit(err)) if err == failure));
}
