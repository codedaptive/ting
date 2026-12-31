// codechi:test rit
use std::collections::BTreeMap;

use shared::EdgeKind;

use super::id_and_edge::id_and_edge;
use crate::database::test_store::edge;
use crate::row::{edge_to_columns, RowError, SqlValue};

fn row(id: Option<SqlValue>) -> BTreeMap<String, SqlValue> {
    let columns = edge_to_columns(&edge("a", "b", EdgeKind::Calls, Some(4))).unwrap();
    let mut row: BTreeMap<String, SqlValue> = columns.into_iter().map(|(name, value)| (name.to_string(), value)).collect();
    if let Some(id) = id {
        row.insert("id".into(), id);
    }
    row
}

#[test]
fn reads_the_row_id_beside_the_edge_and_refuses_a_missing_or_text_id() {
    assert_eq!(id_and_edge(&row(Some(SqlValue::Integer(12)))), Ok((12, edge("a", "b", EdgeKind::Calls, Some(4)))));
    for (id, found) in [(None, SqlValue::Null), (Some(SqlValue::Text("12".into())), SqlValue::Text("12".into()))] {
        assert_eq!(
            id_and_edge(&row(id)),
            Err(RowError::WrongType { column: "id", expected: "integer", found }),
        );
    }
}
