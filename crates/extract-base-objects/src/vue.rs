use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;
use extract_base_positions::WalkSource;
use std::collections::HashSet;

pub(crate) fn find_vue_store_collection_objects<'t>(call: Node<'t>, source: &WalkSource<'_>) -> Vec<Node<'t>> {
    let Some(callee) = call
        .child_by_field_name("function")
        .or_else(|| call.child_by_field_name("constructor"))
    else {
        return Vec::new();
    };
    if !matches!(store_callee_name(callee, *source), "defineStore" | "createStore" | "Store") {
        return Vec::new();
    }
    let Some(args) = call.child_by_field_name("arguments") else {
        return Vec::new();
    };
    args.named_children(&mut args.walk())
        .filter(|n| matches!(n.kind(), "object" | "object_expression"))
        .flat_map(|n| store_collection_objects(n, source))
        .collect()
}

pub(crate) fn store_collection_objects<'t>(config: Node<'t>, source: &WalkSource<'_>) -> Vec<Node<'t>> {
    config
        .named_children(&mut config.walk())
        .filter(|n| n.kind() == "pair")
        .filter_map(|member| {
            let key = member.child_by_field_name("key")?;
            if !matches!(source.node_text(key), "actions" | "mutations" | "getters") {
                return None;
            }
            member
                .child_by_field_name("value")
                .filter(|n| matches!(n.kind(), "object" | "object_expression"))
        })
        .collect()
}

/// Standalone Vue store collections need at least two distinct store keywords.
pub fn looks_like_vue_store_file(ctx: &ExtractorContext) -> bool {
    let Ok(re) =
        regex::Regex::new(r"\bdefineStore\b|\bcreateStore\b|\bVuex\b|\bmutations\b|\bactions\b|\bgetters\b|\bnamespaced\b")
    else {
        return false;
    };
    re.find_iter(ctx.source).map(|m| m.as_str()).collect::<HashSet<_>>().len() >= 2
}

pub(crate) fn store_callee_name<'a>(callee: Node, source: WalkSource<'a>) -> &'a str {
    match callee.kind() {
        "identifier" => source.node_text(callee),
        "member_expression" => source.node_text(callee.child_by_field_name("property").unwrap_or(callee)),
        _ => "",
    }
}
