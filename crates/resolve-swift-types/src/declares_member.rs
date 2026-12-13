//! `SwiftTypes::declares_member`: does the project declare a member on a type or what it inherits?

use resolve_swift_paths::Chain;
use resolve_swift_paths::is_type_kind;
use crate::swift_types::SwiftTypes;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// Anything a `Type.member` call can name when the project declares it (fork `DECLARED_MEMBER_KINDS`): a method, a
/// case, a stored or static property (it may hold a closure), or a nested type being constructed.
fn is_declared_member_kind(kind: NodeKind) -> bool {
    is_type_kind(kind)
        || matches!(
            kind,
            NodeKind::Method
                | NodeKind::Function
                | NodeKind::EnumMember
                | NodeKind::Property
                | NodeKind::Field
                | NodeKind::Variable
                | NodeKind::Constant
        )
}

impl SwiftTypes<'_> {
    /// Whether the project declares `member` on the type `decl` declares at `path` (or an extension of it), or on one
    /// of its project supertypes and protocols (or an extension of one) (fork `declaresMember`). A member of a type
    /// nested in it is not its member: `Tool.Inner.main` is no `Tool.main`. A case named by a keyword is indexed with
    /// its backticks (`` `in` ``) while the call names it bare, so both spellings are asked.
    pub fn declares_member(&self, decl: &Node, path: &str, member: &str) -> bool {
        let mut chain: Option<Chain> = None;
        for name in [member.to_string(), format!("`{member}`")] {
            for n in self.ctx.get_nodes_by_name(&name) {
                if n.language != Language::Swift || !is_declared_member_kind(n.kind) {
                    continue;
                }
                let Some(owner) = self.member_type_path(&n) else {
                    continue;
                };
                if self.is_path(&owner, path) {
                    return true;
                }
                let chain = chain.get_or_insert_with(|| {
                    self.swift_supertype_chain(&self.type_nodes_at(decl, path), path)
                });
                if self.chain_key(&owner, chain).is_some() {
                    return true;
                }
            }
        }
        false
    }
}
