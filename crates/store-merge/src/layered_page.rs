use graph_data::CatalogNode;
use shared_model::UnresolvedReference;
use store_kit::StoreError;
use store_shadow::belongs_to_base;
use store_shadow::decode;
use store_shadow::encode;

/// At most `limit` rows with a layered row id above `after`, ascending, for the layer at `depth`: the base's rows the
/// overlay does not hide (ids unchanged), then the overlay's (ids `encode(depth, rowid)`). `base(after, n)` and
/// `overlay(after, n)` are each layer's own page read. An `after` below `depth << 40` continues in the base, and the
/// base is paged on until `limit` visible rows are found or it runs out, so hidden rows never make a page short;
/// the overlay then starts from its beginning. An `after` at or above it continues in the overlay.
pub fn layered_page<T: PagedRow>(
    depth: u32,
    after: i64,
    limit: usize,
    base: impl Fn(i64, usize) -> Result<Vec<T>, StoreError>,
    overlay: impl Fn(i64, usize) -> Result<Vec<T>, StoreError>,
    hidden: impl Fn(&T) -> bool,
) -> Result<Vec<T>, StoreError> {
    let in_base = belongs_to_base(depth, after);
    let mut rows = Vec::new();
    let mut cursor = after;
    while in_base && rows.len() < limit {
        let wanted = limit - rows.len();
        let page = base(cursor, wanted)?;
        let Some(last) = page.last() else { break };
        cursor = last.row_id();
        let exhausted = page.len() < wanted;
        rows.extend(page.into_iter().filter(|row| !hidden(row)));
        if exhausted {
            break;
        }
    }
    if rows.len() < limit {
        let local_after = if in_base { 0 } else { decode(after).1 };
        for mut row in overlay(local_after, limit - rows.len())? {
            row.set_row_id(encode(depth, row.row_id()));
            rows.push(row);
        }
    }
    Ok(rows)
}

/// A row a paged read hands out, with the row id its next page continues after.
pub trait PagedRow {
    fn row_id(&self) -> i64;
    fn set_row_id(&mut self, id: i64);
}

impl PagedRow for CatalogNode {
    fn row_id(&self) -> i64 {
        self.row_id
    }

    fn set_row_id(&mut self, id: i64) {
        self.row_id = id;
    }
}

/// A pending reference is read with its `id`, so `row_id` is always set; an unset one reads as 0.
impl PagedRow for UnresolvedReference {
    fn row_id(&self) -> i64 {
        self.row_id.unwrap_or(0)
    }

    fn set_row_id(&mut self, id: i64) {
        self.row_id = Some(id);
    }
}
