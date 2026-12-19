use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use super::clear_hidden_totals::clear_hidden_totals;
use super::hidden_stamp::HiddenStamp;
use super::hidden_totals::HiddenTotals;
use crate::StoreError;

pub(super) fn write_hidden_totals(
    rows: &dyn RowStore,
    stamp: &HiddenStamp,
    totals: &HiddenTotals,
) -> Result<(), StoreError> {
    clear_hidden_totals(rows)?;
    let insert = |class: &str, name: &str, count: i64| -> Result<(), StoreError> {
        if count != 0 || class == "stamp" {
            rows.insert("hidden_totals", BTreeMap::from([
                ("class".into(), TypedValue::Text(class.into())),
                ("name".into(), TypedValue::Text(name.into())),
                ("count".into(), TypedValue::Int(count)),
            ])).map_err(StoreError::Kit)?;
        }
        Ok(())
    };
    insert("stamp", "pin", i64::from_ne_bytes(stamp.chain[0].to_ne_bytes()))?;
    insert("stamp", "content", i64::from_ne_bytes(stamp.content.to_ne_bytes()))?;
    for (i, revision) in stamp.chain.iter().enumerate().skip(1) {
        insert("stamp", &format!("below{i}"), i64::from_ne_bytes(revision.to_ne_bytes()))?;
    }
    insert("pending", "", totals.pending)?;
    for (kind, &count) in &totals.nodes {
        insert("node", kind.as_str(), count)?;
    }
    for (kind, &count) in &totals.edges {
        insert("edge", kind.as_str(), count)?;
    }
    for (class, counts) in [("file", &totals.files), ("parsed_files", &totals.parsed_files), ("parsed", &totals.parsed)] {
        for (language, &count) in counts {
            insert(class, language.as_str(), count)?;
        }
    }
    Ok(())
}
