use std::collections::BTreeMap;
use std::str::FromStr;

use persistence_kit::{RowStore, TypedValue};

use super::hidden_stamp::HiddenStamp;
use super::hidden_totals::HiddenTotals;
use crate::row::RowError;
use crate::StoreError;

pub(super) fn read_hidden_totals(rows: &dyn RowStore) -> Result<Option<(HiddenStamp, HiddenTotals)>, StoreError> {
    let mut stamp = BTreeMap::new();
    let mut totals = HiddenTotals::default();
    let stored = rows.query_projected("hidden_totals", &["class", "name", "count"], None, &[], None, None)
        .map_err(StoreError::Kit)?;
    for row in stored {
        let (Some(TypedValue::Text(class)), Some(TypedValue::Text(name)), Some(TypedValue::Int(count))) =
            (row.get("class"), row.get("name"), row.get("count")) else {
                return Ok(None);
            };
        match class.as_str() {
            "stamp" => {
                stamp.insert(name.clone(), u64::from_ne_bytes(count.to_ne_bytes()));
            }
            "pending" => totals.pending = *count,
            "node" => *totals.nodes.entry(key(name)?).or_default() = *count,
            "edge" => *totals.edges.entry(key(name)?).or_default() = *count,
            "file" => *totals.files.entry(key(name)?).or_default() = *count,
            "parsed_files" => *totals.parsed_files.entry(key(name)?).or_default() = *count,
            "parsed" => *totals.parsed.entry(key(name)?).or_default() = *count,
            _ => return Ok(None),
        }
    }
    Ok(decode_stamp(stamp).map(|stamp| (stamp, totals)))
}

fn decode_stamp(mut rows: BTreeMap<String, u64>) -> Option<HiddenStamp> {
    let content = rows.remove("content")?;
    let mut chain = vec![rows.remove("pin")?];
    for i in 1..=rows.len() {
        chain.push(rows.remove(&format!("below{i}"))?);
    }
    Some(HiddenStamp { content, chain })
}

fn key<K: FromStr>(name: &str) -> Result<K, StoreError> {
    name.parse().map_err(|_| StoreError::Row(RowError::UnknownValue { column: "name", value: name.into() }))
}
