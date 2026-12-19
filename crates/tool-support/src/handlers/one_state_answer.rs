use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;

use crate::completeness::Completeness;

pub enum OneStateAnswer {
    Failed(ToolResult),
    Answer {
        body: String,
        tail: String,
        completeness: Option<Completeness>,
        used: Vec<FileRecord>,
    },
    StaleLayerGuidance {
        tail: String,
        completeness: Option<Completeness>,
    },
}
