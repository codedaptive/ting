use graph_data::CatalogNode;
use shared_model::{Language, NodeKind};
use store_row::{catalog_node_from_row, RowError, SqlValue};

fn row() -> [(&'static str, SqlValue); 7] {
    [
        ("id", SqlValue::Text("f".into())),
        ("name", SqlValue::Text("read".into())),
        ("qualified_name", SqlValue::Text("io::read".into())),
        ("kind", SqlValue::Text("function".into())),
        ("language", SqlValue::Text("rust".into())),
        ("file_path", SqlValue::Text("lib.rs".into())),
        ("row_id", SqlValue::Integer(i64::MAX)),
    ]
}

#[test]
fn catalog_decodes_directly_into_graph_data() {
    let node: graph_data::CatalogNode = catalog_node_from_row(&row()[..]).unwrap();
    assert_eq!(
        node,
        CatalogNode {
            id: "f".into(),
            name: "read".into(),
            qualified_name: "io::read".into(),
            kind: NodeKind::Function,
            language: Language::Rust,
            file_path: "lib.rs".into(),
            row_id: i64::MAX,
        }
    );
}

#[test]
fn bad_catalog_columns_name_the_field() {
    let mut cols = row();
    for i in 0..cols.len() {
        let (column, value) = cols[i].clone();
        let mut partial = cols.to_vec();
        partial.remove(i);
        assert_eq!(catalog_node_from_row(&partial[..]), Err(RowError::MissingColumn { column }));
        cols[i].1 = SqlValue::Null;
        assert!(matches!(catalog_node_from_row(&cols[..]), Err(RowError::WrongType { column: c, .. }) if c == column));
        if matches!(column, "kind" | "language") {
            cols[i].1 = SqlValue::Text("bogus".into());
            assert_eq!(catalog_node_from_row(&cols[..]), Err(RowError::UnknownValue { column, value: "bogus".into() }));
        }
        cols[i].1 = value;
    }
}
