//! A graph-backed resolver for testing the order of name searches.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use resolve_language_api::{Decision, LanguageResolver, Searches};
use shared_model::{Language, Node, NodeKind};

/// Leading dots own a name, a trailing bang requires a unique target, and other calls try classes.
pub struct LocalNames(pub Language);

impl LanguageResolver for LocalNames {
    fn allows_fuzzy(&self) -> bool { true }

    fn languages(&self) -> &[Language] {
        std::slice::from_ref(&self.0)
    }

    fn before_name(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Decision {
        match r.reference_name.strip_prefix('.') {
            Some(name) => Decision::Answer(self.unique(name, r, ctx)),
            None => Decision::NotApplicable,
        }
    }

    fn priority(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        let name = r.reference_name.strip_suffix('!')?;
        Some(self.unique(name, r, ctx))
    }

    fn receiver(&self, r: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        let (receiver, method) = r.reference_name.rsplit_once('.')?;
        (search.typed)(receiver, method).unwrap_or_else(|| (search.class)())
    }

    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, _: &'a dyn ResolutionContext,
                      _: bool) -> resolve_language_api::NameRules<'a> {
        resolve_language_api::NameRules {
            admits: Some(Box::new(move |n| n.file_path == r.file_path)),
            order: Some(Box::new(|mut nodes| {
                nodes.sort_by_key(|n| n.start_line);
                nodes
            })),
        }
    }

    fn typed_methods(&self, mut methods: Vec<Node>, _: &str, _: &dyn ResolutionContext) -> Vec<Node> {
        methods.retain(|n| n.is_abstract != Some(true));
        methods
    }

    fn conformances(&self, owner: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
        ctx.get_unresolved_supertype_names(&owner.id)
    }

    fn importable(&self, n: &Node, _: &dyn ResolutionContext) -> bool {
        n.is_exported != Some(false)
    }

    fn reachable(&self, n: &Node, r: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        n.file_path == r.file_path || n.is_exported != Some(false)
    }

    fn fuzzy_target(&self, candidate: &Node, _: &dyn ResolutionContext) -> bool {
        candidate.is_abstract != Some(true)
    }

    fn scope(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Vec<String>> {
        let name = r.reference_name.strip_prefix('@')?;
        Some(ctx.get_nodes_in_file(&r.file_path).into_iter()
            .filter(|n| n.language == self.0 && n.name == name).map(|n| n.id).collect())
    }
}

impl LocalNames {
    fn unique(&self, name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
        let mut nodes = ctx.get_nodes_by_name(name).into_iter().filter(|n| n.language == self.0);
        let first = nodes.next()?;
        nodes.next().is_none().then(|| ResolvedRef::new(r, &first.id, 1.0, ResolvedBy::ExactMatch))
    }
}

/// A call from a single indexed file for exercising the search stages.
pub fn call(name: &str, language: Language) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: "caller".into(), reference_name: name.into(), reference_kind: shared_model::EdgeKind::Calls.into(),
        line: 1, column: 0, file_path: "file".into(), language, candidates: None,
        row_id: None, name_tail: None,
    }
}

/// A method on Box in the requested source file.
pub fn graph_node(id: &str, path: &str, language: Language) -> Node {
    Node {
        id: id.into(), kind: NodeKind::Method, name: "run".into(), qualified_name: "Box::run".into(),
        file_path: path.into(), language, start_line: 1, end_line: 1, start_column: 0, end_column: 0,
        docstring: None, signature: None, visibility: None, is_exported: None, is_async: None, is_static: None,
        is_abstract: None, decorators: None, type_parameters: None, return_type: None, updated_at: 0,
    }
}
