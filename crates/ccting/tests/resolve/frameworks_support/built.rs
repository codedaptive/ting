//! `Built`: what a `Project` run left, read back as the tests assert it: the nodes, every edge, and the resolver's own
//! answers (with the strategy and confidence each one carries).

use ::resolve_base::types::ResolvedRef;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;

pub struct Built {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    resolved: Vec<ResolvedRef>,
}

impl Built {
    pub(super) fn new(nodes: Vec<Node>, edges: Vec<Edge>, resolved: Vec<ResolvedRef>) -> Built {
        Built {
            nodes,
            edges,
            resolved,
        }
    }

    /// Every answer the resolver gave, in the order it gave them.
    pub fn resolved(&self) -> &[ResolvedRef] {
        &self.resolved
    }

    /// Every node of the run: the kernel's, the framework extraction's and the hand-made ones.
    pub fn all_nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Every edge of the run: the kernel's and every edge `create_edges` made.
    pub fn all_edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Every node named `name`.
    pub fn named(&self, name: &str) -> Vec<&Node> {
        self.nodes.iter().filter(|n| n.name == name).collect()
    }

    /// The node with `id`.
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Edges whose endpoints are in this run, as `kind source -> target` using qualified names, sorted.
    pub fn edge_lines(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .edges
            .iter()
            .filter_map(|e| {
                let from = self.node(&e.source)?;
                let to = self.node(&e.target)?;
                Some(format!(
                    "{} {} -> {}",
                    e.kind.as_str(),
                    from.qualified_name,
                    to.qualified_name
                ))
            })
            .collect();
        out.sort();
        out
    }

    /// Known targets of edges of `kind` out of nodes named `source`, each as `file:qualified name`, sorted.
    pub fn targets(&self, source: &str, kind: EdgeKind) -> Vec<String> {
        let mut out: Vec<String> = self
            .edges_from(source)
            .into_iter()
            .filter(|e| e.kind == kind)
            .filter_map(|e| self.node(&e.target))
            .map(|t| format!("{}:{}", t.file_path, t.qualified_name))
            .collect();
        out.sort();
        out
    }

    /// The edges out of the nodes named `source`.
    pub fn edges_from(&self, source: &str) -> Vec<&Edge> {
        let ids: Vec<&str> = self
            .nodes
            .iter()
            .filter(|n| n.name == source)
            .map(|n| n.id.as_str())
            .collect();
        self.edges
            .iter()
            .filter(|e| ids.contains(&e.source.as_str()))
            .collect()
    }

    /// The first edge of `kind` from a node named `source` to a known node named `target`, if any.
    pub fn edge(&self, source: &str, target: &str, kind: EdgeKind) -> Option<&Edge> {
        self.edges_from(source).into_iter().find(|e| {
            e.kind == kind && self.node(&e.target).is_some_and(|t| t.name == target)
        })
    }

    /// The route nodes, sorted by name then line.
    pub fn routes(&self) -> Vec<&Node> {
        let mut routes: Vec<&Node> = self
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Route)
            .collect();
        routes.sort_by(|a, b| (&a.name, a.start_line).cmp(&(&b.name, b.start_line)));
        routes
    }

    /// Per route in `file`, `METHOD /path -> file:name` for each reference edge with a known target, sorted.
    pub fn route_edges(&self, file: &str) -> Vec<String> {
        let mut out = Vec::new();
        for route in self.routes().into_iter().filter(|r| r.file_path == file) {
            for e in self.edges.iter().filter(|e| e.source == route.id && e.kind == EdgeKind::References) {
                if let Some(t) = self.node(&e.target) {
                    out.push(format!("{} -> {}:{}", route.name, t.file_path, t.name));
                }
            }
        }
        out.sort();
        out
    }

    /// Every route's registration line and known handlers, as `METHOD /path :line -> file:qualified` (or `nothing`),
    /// sorted by route name then registration line.
    pub fn route_lines(&self) -> Vec<String> {
        self.routes()
            .into_iter()
            .map(|route| {
                let mut targets: Vec<String> = self
                    .edges
                    .iter()
                    .filter(|e| e.source == route.id && e.kind == EdgeKind::References)
                    .filter_map(|e| self.node(&e.target))
                    .map(|t| format!("{}:{}", t.file_path, t.qualified_name))
                    .collect();
                if targets.is_empty() {
                    targets.push("nothing".into());
                }
                format!("{} :{} -> {}", route.name, route.start_line, targets.join(", "))
            })
            .collect()
    }

    /// The handler nodes of the route named `route`, in edge order.
    pub fn route_handlers(&self, route: &str) -> Vec<&Node> {
        self.routes()
            .into_iter()
            .filter(|r| r.name == route)
            .flat_map(|r| self.edges.iter().filter(move |e| e.source == r.id && e.kind == EdgeKind::References))
            .filter_map(|e| self.node(&e.target))
            .collect()
    }
}
