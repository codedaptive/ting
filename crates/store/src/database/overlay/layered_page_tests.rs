// codechi:test rit
use shared::{Language, NodeKind};

use super::layered_page::layered_page;
use crate::{CatalogNode, StoreError};

const OVERLAY: i64 = 1 << 40;

fn row(row_id: i64, id: &str) -> CatalogNode {
    CatalogNode {
        row_id,
        id: id.into(),
        name: id.into(),
        qualified_name: id.into(),
        kind: NodeKind::Function,
        language: Language::Typescript,
        file_path: "f.ts".into(),
    }
}

/// A layer's own page read over `rows`, as `Store::node_catalog_after` answers.
fn pages(rows: &[CatalogNode]) -> impl Fn(i64, usize) -> Result<Vec<CatalogNode>, StoreError> + '_ {
    move |after, limit| Ok(rows.iter().filter(|r| r.row_id > after).take(limit).cloned().collect())
}

fn ids(rows: &[CatalogNode]) -> Vec<(i64, &str)> {
    rows.iter().map(|r| (r.row_id, r.id.as_str())).collect()
}

#[test]
fn hidden_base_rows_never_make_a_page_short() {
    let base = [row(1, "h1"), row(2, "h2"), row(3, "h3"), row(4, "keep")];
    let overlay = [row(1, "o1")];
    let page = layered_page(1, 0, 2, pages(&base), pages(&overlay), |r| r.id.starts_with('h')).unwrap();
    assert_eq!(ids(&page), [(4, "keep"), (OVERLAY | 1, "o1")]);
}

#[test]
fn pages_of_one_visit_every_visible_row_once_in_ascending_ids() {
    let base = [row(1, "b1"), row(2, "hidden"), row(5, "b5")];
    let overlay = [row(1, "o1"), row(2, "o2")];
    let mut after = 0;
    let mut seen = Vec::new();
    loop {
        let page = layered_page(1, after, 1, pages(&base), pages(&overlay), |r| r.id == "hidden").unwrap();
        let Some(last) = page.last() else { break };
        after = last.row_id;
        seen.extend(ids(&page).into_iter().map(|(id, name)| (id, name.to_string())));
    }
    let expected = [(1, "b1"), (5, "b5"), (OVERLAY | 1, "o1"), (OVERLAY | 2, "o2")];
    assert_eq!(seen, expected.map(|(id, name)| (id, name.to_string())));
}

#[test]
fn a_cursor_in_the_overlay_range_skips_the_base() {
    let base = [row(1, "b1")];
    let overlay = [row(1, "o1"), row(2, "o2"), row(3, "o3")];
    let page = layered_page(1, OVERLAY | 1, 5, pages(&base), pages(&overlay), |_| false).unwrap();
    assert_eq!(ids(&page), [(OVERLAY | 2, "o2"), (OVERLAY | 3, "o3")]);
}

#[test]
fn overlay_ids_carry_this_layers_depth() {
    let overlay = [row(7, "o7")];
    let page = layered_page(3, 0, 1, pages(&[]), pages(&overlay), |_| false).unwrap();
    assert_eq!(ids(&page), [((3_i64 << 40) | 7, "o7")]);
}

#[test]
fn a_zero_limit_reads_nothing() {
    let base = [row(1, "b1")];
    let page = layered_page(1, 0, 0, pages(&base), pages(&base), |_| false).unwrap();
    assert!(page.is_empty());
}
