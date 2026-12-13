//! `sole_c_tail`: the only C type of a name a file can see, when lookup found none.

use resolve_cpp_templates::is_cpp_type;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

/// The one visible C type named by `segments`' last segment whose qualified name is `segments` joined by `::` or
/// ends with `::` and that path, other than `holder`, preferring those in `holder`'s own file; None when there are
/// none or several (fork `lookUpCppClass`'s tail for a declared type, cpp-supertypes.ts:324-333): `Outer::A::B` for
/// `A::B`. Only C: a C++ name no lookup found is outside the project far more often than it is a type of some other
/// scope.
pub(crate) fn sole_c_tail(
    segments: &[String],
    holder: &Node,
    ctx: &dyn ResolutionContext,
    visible: impl Fn(&Node) -> bool,
) -> Option<Node> {
    let path = segments.join("::");
    let suffix = format!("::{path}");
    let tail: Vec<Node> = ctx
        .get_nodes_by_name(segments.last()?)
        .into_iter()
        .filter(|n| {
            is_cpp_type(n)
                && n.language == Language::C
                && n.id != holder.id
                && visible(n)
                && (n.qualified_name == path || n.qualified_name.ends_with(&suffix))
        })
        .collect();
    let own: Vec<&Node> = tail.iter().filter(|n| n.file_path == holder.file_path).collect();
    match own.as_slice() {
        [one] => Some((*one).clone()),
        [] if tail.len() == 1 => tail.into_iter().next(),
        _ => None,
    }
}
