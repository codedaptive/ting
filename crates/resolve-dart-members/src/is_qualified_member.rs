//! `is_qualified_member`: does a qualified name name a member of an owner?

/// Whether `qualified_name` is `<owner>::<name>` (the fork's `` m.qualifiedName === `${o.qualifiedName}::${name}` ``,
/// `name-matcher.ts:5900` and `:5319`), compared without building the joined name per candidate.
pub(crate) fn is_qualified_member(qualified_name: &str, owner: &str, name: &str) -> bool {
    qualified_name.strip_prefix(owner).and_then(|rest| rest.strip_prefix("::")) == Some(name)
}
