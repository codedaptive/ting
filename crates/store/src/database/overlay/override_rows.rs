mod synthesis;

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

mod override_rows_add_cause;
mod override_rows_drop_causes;
mod override_rows_edge;
mod override_rows_hide;
mod override_rows_hide_for;
mod override_rows_predicate;
mod override_rows_reference;
mod override_rows_remove;
mod override_rows_remove_key;
mod override_rows_replace;
mod override_rows_retarget;

pub(super) struct OverrideRows {
    table: &'static str,
    causes: &'static str,
    takes_synthesis: bool,
    key: BTreeMap<String, TypedValue>,
}
