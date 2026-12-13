//! `SwiftTypes::owner_path`: the full path of the type a member is declared on.

use crate::swift_types::SwiftTypes;
use shared_model::Node;
use resolve_swift_paths::is_type_kind;
use shared_model::NodeKind;

impl SwiftTypes<'_> {
    /// The full path of the type a member is declared on (fork `ownerPath`): its qualified name less the member, with
    /// the outermost extension's written path read back (`written_owner_path`), since a qualified name starts at the
    /// outermost declaration in its file and an extension is named by its last segment. `None` for a top-level node.
    pub fn owner_path(&self, member: &Node) -> Option<String> {
        if let Some(hit) = self.memo.owners.get(&member.id) {
            return hit;
        }
        let path = member
            .qualified_name
            .rfind("::")
            .map(|cut| self.written_owner_path(&member.qualified_name[..cut], member));
        self.memo.owners.put(member.id.clone(), path)
    }
}

impl SwiftTypes<'_> {
    /// `path`, a prefix of `member`'s qualified name, with its outermost segment read back as written when that segment
    /// is an `extension` of a nested type enclosing `member` (fork `writtenOwnerPath`): `PackageController::GetRoute`
    /// becomes `API::PackageController::GetRoute` inside `extension API.PackageController {`.
    pub fn written_owner_path(&self, path: &str, member: &Node) -> String {
        let first = path.split("::").next().unwrap_or(path);
        let in_file = self.ctx.shared_nodes_in_file(&member.file_path);
        let outer = in_file
            .iter()
            .filter(|t| {
                t.name == first
                    && is_type_kind(t.kind)
                    && t.start_line <= member.start_line
                    && t.end_line >= member.end_line
            })
            .reduce(|out, t| {
                if t.start_line < out.start_line {
                    t
                } else {
                    out
                }
            });
        match outer.and_then(|o| self.extended_path(o)) {
            Some(extended) => format!("{extended}{}", &path[first.len()..]),
            None => path.to_string(),
        }
    }
}

impl SwiftTypes<'_> {
    /// The path of the type a member is declared on (fork `memberTypePath`): its owner path less the methods the grammar
    /// can nest it under. An `if try await f(a,⏎ b) {` ends a method late, so a member declared after it is indexed as
    /// `Receiver::restore::receivedFacts`. A segment is dropped only where the member's own file indexes a method or
    /// function of exactly that qualified name around it. `None` when no type encloses it (a top-level function). A
    /// method's real local function is read the same way: the index does not tell the two apart, so
    /// `resolve_swift_type_call` declines both.
    pub fn member_type_path(&self, member: &Node) -> Option<String> {
        if let Some(hit) = self.memo.type_owners.get(&member.id) {
            return hit;
        }
        let path = member.qualified_name.rfind("::").and_then(|cut| {
            let in_file = self.ctx.shared_nodes_in_file(&member.file_path);
            let encloses = |qualified: &str| {
                in_file.iter().any(|n| {
                    matches!(n.kind, NodeKind::Method | NodeKind::Function)
                        && n.qualified_name == qualified
                        && n.start_line <= member.start_line
                        && n.end_line >= member.end_line
                })
            };
            let mut prefix = Some(&member.qualified_name[..cut]);
            while let Some(p) = prefix.filter(|p| encloses(p)) {
                prefix = p.rfind("::").map(|up| &p[..up]);
            }
            prefix.map(|p| self.written_owner_path(p, member))
        });
        self.memo.type_owners.put(member.id.clone(), path)
    }
}
