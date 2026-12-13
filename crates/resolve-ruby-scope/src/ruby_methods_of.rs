//! `ruby_methods_of`: the Ruby methods of one name a class or module declares.

use std::collections::HashMap;
use std::sync::Arc;

use resolve_type_memo::RubyMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

/// The Ruby methods `name` of the class or module `owner`: those whose qualified name is `<owner>::<name>`, in index
/// order (fork `rubyMethodsOf`, `name-matcher.ts:8998-9020`). Every Ruby method of the name is grouped by owner once
/// per name and kept in `memo`, since a walk up a class's ancestors asks this of each one.
pub(crate) fn ruby_methods_of(owner: &str, name: &str, ctx: &dyn ResolutionContext, memo: &RubyMemo) -> Vec<Node> {
    let hit = memo.method_owners.lock().ok().and_then(|m| m.get(name).cloned());
    let owners = hit.unwrap_or_else(|| {
        let owners = Arc::new(group_by_owner(name, ctx));
        if let Ok(mut m) = memo.method_owners.lock() {
            m.insert(name.to_string(), Arc::clone(&owners));
        }
        owners
    });
    owners.get(owner).cloned().unwrap_or_default()
}

fn group_by_owner(name: &str, ctx: &dyn ResolutionContext) -> HashMap<String, Vec<Node>> {
    let mut owners: HashMap<String, Vec<Node>> = HashMap::new();
    for n in ctx.shared_nodes_by_name(name).iter() {
        if n.kind != NodeKind::Method || n.language != Language::Ruby {
            continue;
        }
        if let Some(at) = n.qualified_name.rfind("::") {
            owners.entry(n.qualified_name[..at].to_string()).or_default().push(n.clone());
        }
    }
    owners
}
