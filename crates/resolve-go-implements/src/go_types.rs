//! `GoTypes`: the Go types the go-implements pass matches and the memos it reads them through (fork 4fdda779,
//! callback-synthesizer.ts:1132-1415, the locals of `goImplementsEdges`).

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use ::resolve_base_model::context::ResolutionContext;
use crate::go_types_outside::GoOutside;
use crate::go_types_own_methods::GoOwnMethods;
use resolve_synthesis_graph::SynthesisGraph;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use crate::is_go_embedding::is_go_embedding;

/// Each method by its `go_method_key` → the `params/results` arities of its declarations; `None` when one of their
/// signatures does not read, so the name rules nothing out.
pub(crate) type GoArities = HashMap<String, Option<HashSet<String>>>;

/// Each method by its `go_method_key` → the types of each of its declarations (`go_method_types`); `None` when one
/// does not read or a standard-library embedding brings the method.
pub(crate) type GoMethodTypesByName = HashMap<String, Option<Vec<Vec<Option<String>>>>>;

/// One go-implements run's view of the Go types: the implementers (structs and defined types) and interfaces in
/// file, line and id order, the types each embeds, what each embeds from outside the index, and
/// memos of what is derived from them per type id.
pub(crate) struct GoTypes<'a> {
    pub(crate) graph: &'a dyn SynthesisGraph,
    pub(crate) ctx: &'a dyn ResolutionContext,
    pub(crate) implementers: Vec<Node>,
    pub(crate) interfaces: Vec<Node>,
    pub(crate) embeds: HashMap<String, Vec<String>>,
    pub(crate) outside: HashMap<String, GoOutside>,
    pub(crate) own: RefCell<HashMap<String, Rc<GoOwnMethods>>>,
    pub(crate) arities: RefCell<HashMap<String, Rc<GoArities>>>,
    pub(crate) types: RefCell<HashMap<String, Rc<GoMethodTypesByName>>>,
    pub(crate) aliases: OnceCell<HashSet<String>>,
    pub(crate) parameters: RefCell<HashMap<String, Rc<Vec<String>>>>,
}

impl<'a> GoTypes<'a> {
    /// The Go structs and type aliases interleaved, and the Go interfaces, each ordered by file path, start line and
    /// id as the fork's `iterateNodesByKindIn` (:1137-1151); the types each embeds, read off its declared `extends` and
    /// `implements` edges in `edges_out` order and kept when `is_go_embedding` says so with each type's kind, an
    /// interface's as `Interface` (:1153-1158, :1186-1201); and what each embeds from outside the index (`GoTypes::outside`).
    pub fn new(graph: &'a dyn SynthesisGraph, ctx: &'a dyn ResolutionContext) -> GoTypes<'a> {
        let implementers = go_nodes(graph, &[NodeKind::Struct, NodeKind::TypeAlias]);
        let interfaces = go_nodes(graph, &[NodeKind::Interface]);
        let mut ids: Vec<&str> = Vec::new();
        let mut kinds = HashMap::new();
        for (id, kind) in implementers.iter().map(|n| (&n.id, n.kind)).chain(interfaces.iter().map(|i| (&i.id, NodeKind::Interface))) {
            if kinds.insert(id.clone(), kind).is_none() {
                ids.push(id);
            }
        }
        let kind_of = |id: &str| kinds.get(id).copied();
        let mut embeds: HashMap<String, Vec<String>> = HashMap::new();
        for id in &ids {
            for edge in graph.edges_out(id, &[EdgeKind::Extends, EdgeKind::Implements]) {
                if is_go_embedding(&edge, &kind_of) {
                    embeds.entry(edge.source).or_default().push(edge.target);
                }
            }
        }
        let outside = GoTypes::outside(graph, ctx, &ids);
        GoTypes {
            graph,
            ctx,
            implementers,
            interfaces,
            embeds,
            outside,
            own: Default::default(),
            arities: Default::default(),
            types: Default::default(),
            aliases: Default::default(),
            parameters: Default::default(),
        }
    }
}

/// The Go nodes of `kinds` in one list ordered by file path, start line and id.
fn go_nodes(graph: &dyn SynthesisGraph, kinds: &[NodeKind]) -> Vec<Node> {
    let mut nodes: Vec<Node> = kinds
        .iter()
        .flat_map(|kind| graph.nodes_of_kind(*kind))
        .filter(|n| n.language == Language::Go)
        .collect();
    nodes.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
    nodes
}
