use persistence_kit::TypedValue;

use super::{LayerSearchTotals, SearchTotals};
use crate::{Store, StoreError};

impl Store {
    pub fn layer_search_totals(&self) -> Result<Option<LayerSearchTotals>, StoreError> {
        let rows = self.rows().query_projected(
            "layer_search_totals",
            &["side", "documents", "tokens"],
            None, &[], None, None,
        ).map_err(StoreError::Kit)?;
        let mut own = None;
        let mut hidden = None;
        for row in rows {
            let (Some(TypedValue::Text(side)), Some(TypedValue::Int(documents)), Some(TypedValue::Int(tokens))) =
                (row.get("side"), row.get("documents"), row.get("tokens")) else {
                    return Ok(None);
                };
            let totals = SearchTotals {
                documents: u64::from_ne_bytes(documents.to_ne_bytes()),
                tokens: u64::from_ne_bytes(tokens.to_ne_bytes()),
            };
            match side.as_str() {
                "own" => own = Some(totals),
                "hidden" => hidden = Some(totals),
                _ => return Ok(None),
            }
        }
        Ok(own.zip(hidden).map(|(own, hidden)| LayerSearchTotals { own, hidden }))
    }
}
