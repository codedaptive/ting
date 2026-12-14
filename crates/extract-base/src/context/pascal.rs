use ::shared_model::UnresolvedReference;
use std::collections::{HashMap, HashSet};

/// The reference the read makes, the class of the routine it is read in (`""`: none) and the lowercased name.
#[derive(Clone, Debug, PartialEq)]
pub struct PascalRead {
    pub reference: UnresolvedReference,
    pub scope: String,
    pub name: String,
}

/// Everything the Pascal paths of the walk keep between nodes of one file. Empty for every other language.
#[derive(Debug, Default)]
pub struct PascalWalkState {
    /// Lowercased routine name (bare, or dotted from the class on) to node ID, built at the first `defProc`.
    pub method_index: Option<HashMap<String, String>>,
    /// The routines and anonymous methods being walked, innermost last.
    pub scopes: Vec<PascalScope>,
    /// The routine headers of the source text, by line, read once for a broken tree's regions.
    pub text_routines: Option<Vec<PascalTextRoutine>>,
    /// The source split into lines as the fork's `split(/\r?\n/)` splits it, at the first use.
    pub source_lines: Option<Vec<String>>,
    /// Whether the file's tree has errors (the fork's `this.tree.rootNode.hasError`), read at the first use.
    pub tree_broken: Option<bool>,
    /// How many `with` bodies the walk is inside: a bare name there may be the `with` object's.
    pub with_depth: usize,
    /// Per class qualified name, the lowercased names its own data and the unit's data take.
    pub data_name_sets: HashMap<String, HashSet<String>>,
    /// Bare names read in an expression, kept until the file shows which are variables.
    pub reads: Vec<PascalRead>,
    /// Per routine class (`""`: none), the lowercased names the file assigns to or passes to `Inc`/`Dec`.
    pub assigned: HashMap<String, HashSet<String>>,
}

/// The header's line, the class it belongs to, the routine's lowercased name and the names it declares, as
/// `PascalScope` holds them for a parsed routine.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PascalTextRoutine {
    pub line: u32,
    pub class_qn: Option<String>,
    pub routine: Option<String>,
    pub locals: HashMap<String, Option<String>>,
}

/// The names a routine or anonymous method declares, lowercased, each with the class or record type it is declared
/// with (`None`: none a name can stand for), the class the routine belongs to, and the routine's own name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PascalScope {
    pub locals: HashMap<String, Option<String>>,
    pub class_qn: Option<String>,
    pub routine: Option<String>,
    /// The line of the routine's header (0: none), for a broken tree's regions.
    pub start_line: u32,
}
