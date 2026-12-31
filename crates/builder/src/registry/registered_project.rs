use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisteredProject {
    pub root: String,
    pub common_dir: Option<String>,
    pub flags: u32,
    pub registered_at: String,
}
