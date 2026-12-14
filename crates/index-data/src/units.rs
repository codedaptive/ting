//! The unit projection of one index revision, keyed by project-relative folders and node ids.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
pub struct Units {
    pub revision: Option<u64>,
    pub rust_imports: BTreeMap<String, BTreeSet<String>>,
    pub folders: BTreeMap<String, String>,
    pub names: BTreeMap<String, BTreeSet<String>>,
    pub dependencies: BTreeMap<String, BTreeSet<String>>,
    pub imports: BTreeSet<ImportSite>,
    pub effects: BTreeMap<String, BTreeSet<(String, u32, String)>>,
    pub forwards: BTreeMap<String, u32>,
    pub bodies: BTreeMap<String, (String, usize)>,
    pub identifiers: BTreeMap<String, BTreeSet<String>>,
    pub reexports: BTreeMap<(String, u32, String), String>,
    pub bindings: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
    pub unbound: BTreeSet<(String, String)>,
    pub imports_at: BTreeMap<String, BTreeSet<u32>>,
    pub public: BTreeSet<String>,
    pub tests: BTreeSet<String>,
    pub reasons: Vec<(String, String)>,
    pub data_files: usize,
    pub unsupported: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct ImportSite {
    pub file: String,
    pub line: u32,
    pub target: String,
    pub name: String,
}

/// Indexed definitions and uses from the same revision as their workspace membership.
/// The flag on an edge records a name-only binding (rule 50).
#[derive(Clone, Default)]
pub struct UnitIndex {
    pub units: Units,
    pub nodes: BTreeMap<String, shared_model::Node>,
    pub edges: Vec<(shared_model::Edge, bool)>,
}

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
