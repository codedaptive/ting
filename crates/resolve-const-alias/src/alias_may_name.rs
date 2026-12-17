//! `alias_may_name`: the fork's `aliasMayName` (4fdda779 const-alias-synthesizer.ts:242-254, with
//! `MAX_NAMES_LOOKED_UP` :61-62 and `ALIAS_KINDS` / `ALIAS_LANGUAGES` :40-41).

use std::collections::HashSet;

use crate::aliased_paths::aliased_paths;
use crate::is_fn_kind::is_fn_kind;
use crate::is_value::is_value;
use resolve_jsx_candidates::is_js_family;
use ::shared_model::{Language, Node, NodeKind};
use graph_data::GraphError;
use graph_api::TopLevelSignatureReads;

/// Changed definitions a sync looks each alias up by. Past this it has changed enough to redraw them all (fork :61).
const MAX_NAMES_LOOKED_UP: usize = 64;

/// Whether a module-level value in the project names one of the definitions a sync just changed. `const late =
/// fns.join` gets its edge from a sync that adds `join` to `fns.ts`: that file has nothing else to mark it as read
/// by a pass, and the alias's own file is not among those the sync touches. Only TypeScript, JavaScript, TSX and
/// JSX functions, methods, components, constants and variables count. With no such definition the answer is
/// `false`; once their distinct names pass 64 it is `true` without a lookup; otherwise the store is asked once for
/// the names in first-seen order, and the answer is `true` when a constant or variable's `= …` signature hands on a
/// path whose last segment is one of the names. A store error is returned, never read as an answer.
pub fn alias_may_name(reads: &dyn TopLevelSignatureReads, defined: &[Node]) -> Result<bool, GraphError> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut names: Vec<&str> = Vec::new();
    for n in defined.iter().filter(|n| is_js_family(n.language) && (is_fn_kind(n) || is_value(n))) {
        if seen.insert(&n.name) {
            if seen.len() > MAX_NAMES_LOOKED_UP {
                return Ok(true);
            }
            names.push(&n.name);
        }
    }
    if names.is_empty() {
        return Ok(false);
    }
    let signatures = reads.top_level_signatures_mentioning(
        &[NodeKind::Constant, NodeKind::Variable],
        &[Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx],
        &names,
    )?;
    Ok(signatures.iter().any(|signature| {
        signature.strip_prefix("= ").is_some_and(|rest| {
            aliased_paths(rest)
                .iter()
                .any(|path| seen.contains(path.rsplit('.').next().unwrap_or_default()))
        })
    }))
}
