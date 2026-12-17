//! Source facts stored on containment edges.
use std::collections::{BTreeMap, BTreeSet};

/// Version two preserves free names and distinguishes pure forwarders.
pub const FUNCTION_FACTS_VERSION: u8 = 2;

/// Stored on the containment edge into the definition.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct FunctionFacts {
    pub version: u8,
    pub forwarded: Option<u32>,
    pub body: Option<(String, usize)>,
    pub public: bool,
    pub test: bool,
    pub identifiers: BTreeSet<String>,
}

/// Stored once on a file's first containment edge.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct FileFacts {
    pub modules: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub public_types: BTreeSet<String>,
    pub effects: Vec<(u32, String)>,
    pub roots: Vec<(u32, String)>,
    pub constants: BTreeMap<String, String>,
    pub symbolic: Vec<(u32, String, String)>,
    pub unknown: Vec<u32>,
    pub imports: Vec<(u32, String, bool)>,
}
