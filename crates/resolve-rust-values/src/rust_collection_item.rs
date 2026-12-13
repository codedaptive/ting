//! `rust_collection_item`: infer items for listed collection/iterator names only when no project type declares the name.

use resolve_rust_tokens::split_rust_top_level;
use resolve_rust_types::rust_path_head;
use resolve_rust_context::RustCx;
use shared_model::Language;
use shared_model::NodeKind;

pub(crate) fn rust_collection_item(
    text: &str,
    projection: Option<&str>,
    cx: RustCx,
) -> Option<String> {
    let (_, name, args) = rust_path_head(text)?;
    if cx.ctx.get_nodes_by_name(&name).iter().any(|n| {
        n.language == Language::Rust
            && matches!(
                n.kind,
                NodeKind::Struct
                    | NodeKind::Enum
                    | NodeKind::Union
                    | NodeKind::TypeAlias
                    | NodeKind::Trait
            )
    }) {
        return None;
    }
    let args: Vec<_> = split_rust_top_level(&args, b',')
        .into_iter()
        .filter(|a| !a.starts_with('\''))
        .collect();
    match (name.as_str(), args.len()) {
        (
            "Vec" | "VecDeque" | "HashSet" | "BTreeSet" | "BinaryHeap" | "LinkedList" | "Option"
            | "IndexSet" | "SmallVec",
            n,
        ) => (projection.is_none() && n == 1).then(|| args[0].to_string()),
        ("HashMap" | "BTreeMap" | "IndexMap" | "Iter" | "IterMut" | "IntoIter" | "Drain", 2) => {
            Some(projected_item(&args, projection))
        }
        ("Iter" | "IterMut" | "IntoIter" | "Drain", 1) | ("Keys" | "IntoKeys", 2) => {
            Some(args[0].to_string())
        }
        ("Values" | "ValuesMut" | "IntoValues", 2) => Some(args[1].to_string()),
        _ => None,
    }
}

fn projected_item(args: &[&str], projection: Option<&str>) -> String {
    match projection {
        Some("keys" | "into_keys") => args[0].to_string(),
        Some(_) => args[1].to_string(),
        None => format!("({}, {})", args[0], args[1]),
    }
}
