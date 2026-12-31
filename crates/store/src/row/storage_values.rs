use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use super::sql_value::SqlValue;
use super::typed_value::typed_value;

pub fn storage_values(columns: Vec<(&'static str, SqlValue)>) -> BTreeMap<String, TypedValue> {
    columns
        .into_iter()
        .map(|(name, value)| (name.to_string(), typed_value(value)))
        .collect()
}
