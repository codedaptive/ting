//! `pascal_name_index`: every Pascal node by its lowercased name, read once per run.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

use crate::pascal_memo::PascalMemo;

/// The project's Pascal nodes keyed by name lowercased, each list in the order of the indexed files (sorted) and of
/// the nodes in each. The context's lowercase lookup (`shared_nodes_by_lower_name`, the fork's `getNodesByLowerName`,
/// pascal-scope.ts:682) is not used: the index is built from every file's nodes on the first call and kept in the memo
/// for the run.
pub fn pascal_name_index<'m>(ctx: &dyn ResolutionContext, memo: &'m PascalMemo) -> &'m HashMap<String, Vec<Node>> {
    memo.names.get_or_init(|| {
        let mut by_lower: HashMap<String, Vec<Node>> = HashMap::new();
        for file in ctx.get_all_files() {
            for n in ctx.shared_nodes_in_file(&file).iter().filter(|n| n.language == Language::Pascal) {
                by_lower.entry(n.name.to_lowercase()).or_default().push(n.clone());
            }
        }
        by_lower
    })
}
