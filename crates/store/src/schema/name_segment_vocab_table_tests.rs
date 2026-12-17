// codechi:test zut
use persistence_kit::ColumnType;

#[test]
fn zut_segment_vocab_table_declares_segment_and_name_keyed_by_both() {
    let table = super::name_segment_vocab_table::name_segment_vocab_table();
    assert_eq!(table.name, "name_segment_vocab");
    let columns: Vec<_> = table.columns.iter().map(|column| (column.name.as_str(), &column.column_type)).collect();
    assert_eq!(columns, [("segment", &ColumnType::Text), ("name", &ColumnType::Text)]);
    assert_eq!(table.primary_key, ["segment", "name"]);
}
