//! `is_objc_self_send_target`: can a message to `self` or `super` mean this node?

use shared_model::Node;
use shared_model::NodeKind;

/// Whether a message to `self` (or, with `to_super`, to `super`) sent from inside `hierarchy` (`objc_hierarchy_at`: the
/// sender's class first, `None` outside any class) from `from_file` can mean `n` (fork `isObjcSelfSendTarget`).
///
/// A method, property or field must be a member of a class in the hierarchy: SDWebImage's `[self class]` went to
/// SDWeakProxy's `class` 71 times. `[super m]` goes past the class it is written in. When tree-sitter-objc loses an
/// `@implementation` its methods are indexed as functions: one in the sender's own file, or in the file named after a
/// class of the hierarchy, still counts (any does when the sender's own class was lost too); a function elsewhere is
/// never what `[super init]` sends to.
pub(crate) fn is_objc_self_send_target(
    n: &Node,
    hierarchy: Option<&[String]>,
    from_file: &str,
    to_super: bool,
) -> bool {
    let own = hierarchy.and_then(|h| h.first());
    if matches!(
        n.kind,
        NodeKind::Method | NodeKind::Property | NodeKind::Field
    ) {
        let Some((owner, _)) = n.qualified_name.rsplit_once("::") else {
            return true;
        };
        let Some(hierarchy) = hierarchy else {
            return true;
        };
        return hierarchy.iter().any(|c| c == owner)
            && !(to_super && own.is_some_and(|o| o == owner));
    }
    if n.file_path == from_file {
        return !to_super;
    }
    let Some(hierarchy) = hierarchy else {
        return true;
    };
    let file = n.file_path.rsplit('/').next().unwrap_or(&n.file_path);
    let base = match file.rfind('.') {
        Some(dot)
            if file[dot + 1..]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_') =>
        {
            &file[..dot]
        }
        _ => file,
    };
    hierarchy.iter().any(|c| c == base) && !(to_super && own.is_some_and(|o| o == base))
}
