use extract_base_context::Walker as _;
use crate::pascal::{pascal_local_type, PASCAL_ROUTINE_TYPE};
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// `Target`: the target's name or dotted name as resolution looks it up (`Callback`, `FEvents.OnGet`, a local as its
/// declared type `:TGet`). `Mode`: the name mode the target's declaration gives the value instead (`ref` for a local
/// declared with a routine type written out, `read` for one declared with a type no name stands for).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PascalAssignedTo {
    Target(String),
    Mode(&'static str),
}

/// The target's name or dotted name, its head written as its declared type when the routine declares it
/// (`:TGet.OnGet`); the mode itself for a bare local declared with a routine type written out (`ref`) or with no
/// type a name stands for (`read`); `None` when the target is no name (`Items[0]`, `TFoo(X).OnGet`) or a dotted
/// name from such a local. `text` is the text header whose declarations a broken tree's name also sees.
pub(crate) fn pascal_assignment_target(
    ctx: &NativeWalker,
    target: Option<Node>,
    text: Option<usize>,
) -> Option<PascalAssignedTo> {
    let target = target?;
    let mut links = match target.kind() {
        "identifier" => vec![ctx.walk_source().node_text(target).to_string()],
        "exprDot" => pascal_identifier_path(ctx, target)?,
        _ => return None,
    };
    if let Some(local) = pascal_local_type(ctx, &links[0].to_lowercase(), text) {
        let opaque = local.as_deref().is_none_or(|declared| declared == PASCAL_ROUTINE_TYPE);
        if opaque && links.len() == 1 {
            return Some(PascalAssignedTo::Mode(if local.is_some() { "ref" } else { "read" }));
        }
        match local {
            Some(declared) if !opaque => links[0] = format!(":{declared}"),
            _ => return None,
        }
    }
    Some(PascalAssignedTo::Target(links.join(".")))
}

/// `FProvider.Value` is `[FProvider, Value]`, `Self.A.B` is `[Self, A, B]`: each `exprDot`'s last named child, from
/// the outermost in, down to an identifier head. `None` when a link or the head is anything else.
pub(crate) fn pascal_identifier_path(ctx: &NativeWalker, dot: Node) -> Option<Vec<String>> {
    let mut links = Vec::new();
    let mut n = dot;
    while n.kind() == "exprDot" {
        let last = n
            .named_child(n.named_child_count().checked_sub(1)?)
            .filter(|l| l.kind() == "identifier")?;
        links.push(ctx.walk_source().node_text(last).to_string());
        n = n.named_child(0)?;
    }
    if n.kind() != "identifier" {
        return None;
    }
    links.push(ctx.walk_source().node_text(n).to_string());
    links.reverse();
    Some(links)
}

/// For a `type` or `typeref`: `TFoo` is `TFoo`, `Sys.TFoo` is `TFoo`, `TList<T>` is `TList`; anything a single
/// identifier does not name (a pointer, an array, a routine type) is `None`.
pub(crate) fn pascal_type_name(ctx: &NativeWalker, declared: Option<Node>) -> Option<String> {
    let reference = match declared {
        Some(t) if t.kind() == "type" => t.named_child(0),
        other => other,
    }
    .filter(|r| r.kind() == "typeref")?;
    let named = reference.named_child(0)?;
    let id = match named.kind() {
        "typerefDot" => named.named_child(named.named_child_count().checked_sub(1)?),
        "typerefTpl" => named.named_child(0),
        _ => Some(named),
    }
    .filter(|id| id.kind() == "identifier")?;
    Some(ctx.walk_source().node_text(id).to_string())
}
