use std::collections::HashSet;

use ::shared::UnresolvedReference;

use crate::database::base::store_error::StoreError;

pub(in crate::database) fn count_hidden_pending_pages(
    page: usize,
    read: impl Fn(i64, usize) -> Result<Vec<UnresolvedReference>, StoreError>,
    hides: impl Fn(&UnresolvedReference) -> bool,
) -> Result<usize, StoreError> {
    let mut hidden = HashSet::new();
    let mut after = 0;
    loop {
        let rows = read(after, page)?;
        let Some(last) = rows.last().and_then(|row| row.row_id) else {
            break;
        };
        after = last;
        hidden.extend(rows.iter().filter(|row| hides(row)).filter_map(|row| row.row_id));
    }
    Ok(hidden.len())
}
