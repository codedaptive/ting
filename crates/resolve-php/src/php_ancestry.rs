//! `php_ancestry`: every type a set of PHP types reaches up their hierarchy.

use crate::is_php_type_kind::is_php_type_kind;
use crate::php_ancestry_type::PhpAncestry;
use crate::php_supertype_qns::php_supertype_qns;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use std::collections::VecDeque;

/// Ancestry cap: the walk stops once it holds this many qualified names (fork `qns.size < 80`).
const MAX_QNS: usize = 80;

/// Every type `start` reaches through `extends` and trait `use` (`php_supertype_qns`), breadth first, stopping once
/// 80 names are held, and whether it left the repository on the way (fork `phpAncestry`, `name-matcher.ts:9248-9269`).
/// Computed on every call; the fork's per-context memo returns the same value.
pub(crate) fn php_ancestry(start: &[String], ctx: &dyn ResolutionContext) -> PhpAncestry {
    let mut found = PhpAncestry::default();
    let mut queue: VecDeque<String> = start.iter().cloned().collect();
    while found.qns.len() < MAX_QNS {
        let Some(qn) = queue.pop_front() else { break };
        if !found.qns.insert(qn.clone()) {
            continue;
        }
        let decls: Vec<_> = ctx
            .get_nodes_by_qualified_name(&qn)
            .into_iter()
            .filter(|d| d.language == Language::Php && is_php_type_kind(d.kind))
            .collect();
        if decls.is_empty() {
            found.leaves_repo = true;
        }
        for decl in &decls {
            queue.extend(php_supertype_qns(decl, ctx));
        }
    }
    found
}
