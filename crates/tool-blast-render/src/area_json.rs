//! `area_json`: an area as the json report prints it.

use tool_blast_radius::Area;
use serde_json::{json, Value};

/// `a` in the fork's object order (blast.ts:460-463): `label`, `labelSource` (always `"symbol"`), `key`,
/// `files`, `seeds`, `tests`, `testFiles`, `changedTestFiles`, `reached`, `behavioural`, `unreached`,
/// `seedNames`.
pub(crate) fn area_json(a: &Area) -> Value {
    json!({
        "label": a.label,
        "labelSource": "symbol",
        "key": a.key,
        "files": a.files,
        "seeds": a.seeds,
        "tests": a.tests.as_str(),
        "testFiles": a.test_files,
        "changedTestFiles": a.changed_test_files,
        "reached": a.reached,
        "behavioural": a.behavioural,
        "unreached": a.unreached,
        "seedNames": a.seed_names,
    })
}
