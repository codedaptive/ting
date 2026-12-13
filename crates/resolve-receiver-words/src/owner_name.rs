//! `owner_name`: the simple name of a member's owner.

use shared_model::Node;

/// The owner's own name of a member: the last `::`/`.` segment of its qualified name before the final `::`
/// (`Store` for `App.Kit::Store::save`). `None` when the qualified name has no owner before a `::`.
pub fn owner_name(member: &Node) -> Option<&str> {
    let (owner_path, _) = member.qualified_name.rsplit_once("::")?;
    if owner_path.is_empty() {
        return None;
    }
    let owner = owner_path.rsplit("::").next().unwrap_or(owner_path);
    Some(owner.rsplit('.').next().unwrap_or(owner))
}
