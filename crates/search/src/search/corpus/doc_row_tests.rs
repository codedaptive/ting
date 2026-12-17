// codechi:test zit
use persistence_kit::TypedValue;

use super::doc_row::doc_row;
use super::doc_tier::DocTier;

#[test]
fn the_tier_is_stored_as_its_discriminant() {
    let row = doc_row("n1", "a.ts", 5, DocTier::Retired);
    assert_eq!(row["node_id"], TypedValue::Text("n1".into()));
    assert_eq!(row["file_path"], TypedValue::Text("a.ts".into()));
    assert_eq!(row["length"], TypedValue::Int(5));
    assert_eq!(row["tier"], TypedValue::Int(2));
    assert_eq!(row.len(), 4);
}
