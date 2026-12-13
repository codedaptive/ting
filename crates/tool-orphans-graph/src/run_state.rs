//! `RunState`: one `find_orphans` run's seams and the caches its rules share.

use tool_orphans_model::{IncomingUse, OrphanNode, OrphansIo, OrphansStore};
use tool_orphans_parse::FileParse;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

/// The seams of one run and what it has read through them, each read once.
pub struct RunState<'a> {
    /// The index.
    pub store: &'a dyn OrphansStore,
    /// The file texts and the search.
    pub io: &'a dyn OrphansIo,
    /// The languages (`rust`, `swift`) with an added symbol: only files of these are parsed.
    pub(super) parsed_languages: Vec<String>,
    /// Nodes by id, with columns and language.
    pub(super) nodes: HashMap<String, OrphanNode>,
    /// File texts by path; `None` when unreadable.
    pub(super) texts: HashMap<String, Option<Rc<str>>>,
    /// File lines by path; `None` when unreadable.
    pub(super) lines: HashMap<String, Option<Rc<[String]>>>,
    /// File parses by path; `None` when there is none.
    pub(super) parses: HashMap<String, Option<Rc<FileParse>>>,
    /// The `contains` parents of every node whose ancestry was read.
    pub parents: HashMap<String, Vec<String>>,
    /// The containing type nodes of each added symbol.
    pub containing: HashMap<String, Vec<OrphanNode>>,
    /// Type nodes by (language, name), for the Swift grouping.
    pub(super) groups: HashMap<(String, String), Vec<OrphanNode>>,
    /// Swift type paths by node id; `None` when unproven.
    pub(super) type_keys: HashMap<String, Option<String>>,
    /// Incoming uses by target id, `contains` and `exports` dropped.
    pub uses: HashMap<String, Vec<IncomingUse>>,
    /// `implements` / `extends` targets by source id.
    pub conformances: HashMap<String, Vec<String>>,
    /// Member names by container id.
    pub members: HashMap<String, BTreeSet<String>>,
    /// Whether a type is declared under `@main`, by id.
    pub main_types: HashMap<String, bool>,
}

impl<'a> RunState<'a> {
    /// A run over `store` and `io` with nothing read yet.
    pub fn new(store: &'a dyn OrphansStore, io: &'a dyn OrphansIo) -> Self {
        Self {
            store,
            io,
            parsed_languages: Vec::new(),
            nodes: HashMap::new(),
            texts: HashMap::new(),
            lines: HashMap::new(),
            parses: HashMap::new(),
            parents: HashMap::new(),
            containing: HashMap::new(),
            groups: HashMap::new(),
            type_keys: HashMap::new(),
            uses: HashMap::new(),
            conformances: HashMap::new(),
            members: HashMap::new(),
            main_types: HashMap::new(),
        }
    }
}
