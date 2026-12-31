// codechi:test rit
use shared::{Language, NodeKind};

use super::paged_row::PagedRow;
use crate::database::test_store::reference;
use crate::CatalogNode;

#[test]
fn a_catalog_row_pages_by_its_row_id() {
    let mut row = CatalogNode {
        row_id: 7,
        id: "n".into(),
        name: "n".into(),
        qualified_name: "n".into(),
        kind: NodeKind::Function,
        language: Language::Typescript,
        file_path: "n.ts".into(),
    };
    assert_eq!(PagedRow::row_id(&row), 7);
    row.set_row_id(9);
    assert_eq!(row.row_id, 9);
}

#[test]
fn a_reference_pages_by_its_row_id_and_an_unset_one_reads_as_zero() {
    let mut row = reference("a", "b", "a.ts");
    assert_eq!(PagedRow::row_id(&row), 0);
    row.set_row_id(5);
    assert_eq!(row.row_id, Some(5));
    assert_eq!(PagedRow::row_id(&row), 5);
}
