use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum LayerState {
    Queued,
    Running,
    Failed { message: String },
    Built,
    OlderFormat,
}
