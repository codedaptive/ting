//! The method a Go struct runs for one it does not declare, through its embeddings (fork 4fdda779,
//! callback-synthesizer.ts:1626-1738, `GoPromotion` and `goPromotions`).

use std::collections::{HashMap, HashSet};

use crate::interface_base_methods::methods_of;
use resolve_go_standard::go_method_key;
use resolve_go_implements::is_go_embedding;
use resolve_synthesis_graph::SynthesisGraph;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind};

/// Which embedded type's methods a Go struct runs for the method keyed `key` (a `go_method_key`) it does not declare,
/// with the line of the struct's own embedding they come through (0 when that edge has none). Picked as Go's selector
/// picks it: breadth-first through the embeddings, the shallowest depth holding the method wins, and nothing is
/// selected when it occurs more than once at that depth, one type reached along two paths included. A type met at a
/// shallower depth is not walked again. An embedded interface brings its whole method set at its own depth, and a
/// method it provides is a dynamic call once more, so that is no promotion either. Struct fields are not in the
/// graph, so a field hiding a promoted method is not seen. Answers are memoized for the closure's life.
pub(crate) fn go_promotions(graph: &dyn SynthesisGraph) -> impl FnMut(&str, &str) -> Option<(Vec<Node>, u32)> + '_ {
    let mut reads = Reads { graph, kinds: HashMap::new(), embeds: HashMap::new(), ifaces: HashMap::new(), methods: HashMap::new() };
    let mut memo = HashMap::new();
    move |struct_id, key| {
        memo.entry(format!("{struct_id}>{key}")).or_insert_with(|| reads.promotion(struct_id, key)).clone()
    }
}

/// The paths reaching a type at the current depth, and the line of the struct's embedding the first of them starts with.
type Reach = (u64, u32);

struct Reads<'a> {
    graph: &'a dyn SynthesisGraph,
    kinds: HashMap<String, Option<NodeKind>>,
    embeds: HashMap<String, Vec<Edge>>,
    ifaces: HashMap<String, HashSet<String>>,
    methods: HashMap<String, Vec<Node>>,
}

impl Reads<'_> {
    fn promotion(&mut self, struct_id: &str, key: &str) -> Option<(Vec<Node>, u32)> {
        let mut level = HashMap::from([(struct_id.to_string(), (1, 0))]);
        let mut met = HashSet::from([struct_id.to_string()]);
        let mut depth = 0;
        while !level.is_empty() {
            let next = self.next_level(&level, &met, depth);
            let mut paths = 0u64;
            let mut provider = None;
            for (id, (reach, _)) in &next {
                met.insert(id.clone());
                if self.provides(id, key) {
                    paths = paths.saturating_add(*reach);
                    provider = Some(id);
                }
            }
            if let Some(id) = provider {
                if paths != 1 || self.kind_of(id) == Some(NodeKind::Interface) {
                    return None;
                }
                let methods = methods_of(self.graph, &mut self.methods, id);
                return Some((methods.into_iter().filter(|m| go_method_key(m) == key).collect(), next[id].1));
            }
            level = next;
            depth += 1;
        }
        None
    }

    fn next_level(&mut self, level: &HashMap<String, Reach>, met: &HashSet<String>, depth: u32) -> HashMap<String, Reach> {
        let mut next = HashMap::<String, Reach>::new();
        for (id, &(paths, line)) in level {
            // An interface's embeddings are its method set, not types it promotes from.
            if self.kind_of(id) == Some(NodeKind::Interface) {
                continue;
            }
            for edge in self.embeds(id) {
                if met.contains(&edge.target) {
                    continue;
                }
                let first = if depth == 0 { edge.line.unwrap_or(0) } else { line };
                next.entry(edge.target).and_modify(|to| to.0 = to.0.saturating_add(paths)).or_insert((paths, first));
            }
        }
        next
    }

    fn provides(&mut self, id: &str, key: &str) -> bool {
        if self.kind_of(id) == Some(NodeKind::Interface) {
            return self.iface_methods(id).contains(key);
        }
        methods_of(self.graph, &mut self.methods, id).iter().any(|m| go_method_key(m) == key)
    }

    /// The keys of an interface's whole method set, its embedded interfaces' included.
    fn iface_methods(&mut self, id: &str) -> HashSet<String> {
        if let Some(keys) = self.ifaces.get(id) {
            return keys.clone();
        }
        let mut keys = HashSet::new();
        let mut reached = HashSet::from([id.to_string()]);
        let mut pending = vec![id.to_string()];
        while let Some(at) = pending.pop() {
            keys.extend(methods_of(self.graph, &mut self.methods, &at).iter().map(go_method_key));
            for edge in self.embeds(&at) {
                if reached.insert(edge.target.clone()) {
                    pending.push(edge.target);
                }
            }
        }
        self.ifaces.insert(id.into(), keys.clone());
        keys
    }

    /// The embedding edges out of `id`, one per target.
    fn embeds(&mut self, id: &str) -> Vec<Edge> {
        if let Some(edges) = self.embeds.get(id) {
            return edges.clone();
        }
        let out = self.graph.edges_out(id, &[EdgeKind::Extends, EdgeKind::Implements]);
        // is_go_embedding reads kinds through a plain Fn, so the memo is filled first.
        self.kind_of(id);
        for edge in &out {
            self.kind_of(&edge.target);
        }
        let kinds = &self.kinds;
        let kind_of = |node: &str| kinds.get(node).copied().flatten();
        let mut targets = HashSet::new();
        let edges: Vec<Edge> = out
            .into_iter()
            .filter(|edge| is_go_embedding(edge, &kind_of) && targets.insert(edge.target.clone()))
            .collect();
        self.embeds.insert(id.into(), edges.clone());
        edges
    }

    /// A Go struct's, interface's or defined type's kind; `None` for any other node.
    fn kind_of(&mut self, id: &str) -> Option<NodeKind> {
        if let Some(kind) = self.kinds.get(id) {
            return *kind;
        }
        let kind = self
            .graph
            .node_by_id(id)
            .filter(|node| node.language == Language::Go)
            .map(|node| node.kind)
            .filter(|kind| matches!(kind, NodeKind::Struct | NodeKind::Interface | NodeKind::TypeAlias));
        self.kinds.insert(id.into(), kind);
        kind
    }
}
