use std::collections::BTreeMap;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Int, Text};

use super::generation_pins_match::generation_pins_match;
use super::require_generation::require_generation;
use super::require_layer::require_layer;
use super::{OwnLayerKey, PublishOutcome, StoreState};
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::text;
use crate::StoreError;

pub(super) fn publish_generation(
    rows: &dyn RowStore, key: &OwnLayerKey, generation: u64, chain: &[String],
) -> Result<PublishOutcome, StoreError> {
    let missing = || StoreError::NotInRegistry {
        what: format!("publishing generation {}/{}#{generation}", key.folder, key.index_folder),
    };
    let refusal = |error| match error {
        StoreError::NotInRegistry { .. } => missing(),
        other => other,
    };
    let layer = require_layer(rows, key).map_err(refusal)?;
    let (number, predicate) = require_generation(rows, key, generation).map_err(refusal)?;
    let table = "registry_own_generations";
    let state = query_mapped(rows, table, Some(&predicate), &[], None, |row| {
        StoreState::parse(&text(row, "state")?)
    })?.pop();
    if state != Some(StoreState::Publishing) {
        return Err(missing());
    }
    let pins = "registry_generation_pins";
    let recorded = query_mapped(rows, pins, Some(&generation_pins_match(rows, key, number)?),
        &ascending(pins, &["depth"]), None, |row| text(row, "identity"))?;
    let (state, outcome) = if recorded == chain {
        let values = BTreeMap::from([("current_generation".into(), Int(number))]);
        rows.update("registry_own_layers", values, &layer).map_err(StoreError::Kit)?;
        (StoreState::Published, PublishOutcome::Published)
    } else {
        (StoreState::Retiring, PublishOutcome::Discarded)
    };
    let values = BTreeMap::from([("state".into(), Text(state.as_str().into()))]);
    rows.update(table, values, &predicate).map_err(StoreError::Kit)?;
    Ok(outcome)
}
