//! Rule 73 arguments and answer for an admitted project.
pub mod render;
use index_data::units::{UnitIndex, Units};
use serde_json::{Map, Value};

/// Validate the request before opening either read. Both operations come from the same project.
pub fn answer(
    args: &Map<String, Value>,
    units: impl FnOnce() -> Result<Units, String>,
    read: impl FnOnce(Units) -> Result<UnitIndex, String>,
) -> Result<Value, String> {
    let selection: Vec<String> = args
        .get("units")
        .map(|value| serde_json::from_value(value.clone()))
        .transpose()
        .map_err(|_| "units must be an array of unit names")?
        .unwrap_or_default();
    if selection.iter().any(|s| s.trim().is_empty()) {
        return Err("a unit name cannot be empty".into());
    }
    let all = args
        .get("all")
        .map(|v| v.as_bool().ok_or("all must be a boolean"))
        .transpose()?
        .unwrap_or(false);
    let index = read(units()?)?;
    Ok(refactor_candidates::candidates(&index, &selection, all))
}
