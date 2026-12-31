use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;

use ::shared::Node;

#[derive(Debug, Default)]
pub struct MemoryContext {
    pub(super) nodes: Vec<Node>,
    pub(super) by_id: HashMap<String, usize>,
    pub(super) by_name: HashMap<String, Vec<usize>>,
    pub(super) by_qualified_name: HashMap<String, Vec<usize>>,
    pub(super) by_file: HashMap<String, Vec<usize>>,
    pub(super) importers: HashMap<String, BTreeSet<String>>,
    pub(super) indexed: BTreeSet<String>,
    pub(super) disk: BTreeMap<String, String>,
    pub(super) supertype_ids: Mutex<HashMap<String, Vec<String>>>,
    pub(super) unresolved_supertypes: Mutex<HashMap<String, Vec<String>>>,
    pub(super) supertype_generation: AtomicU64,
}
