use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveAnswer {
    pub removed: bool,
    pub kept: Vec<String>,
    pub kept_reasons: BTreeMap<String, String>,
    pub unlinked: Vec<String>,
}
