//! `SwiftTypes::module_qualified`: is a path the owner behind a module qualifier?

use resolve_swift_paths::is_type_kind;
use crate::swift_types::SwiftTypes;
use shared_model::Language;
use resolve_swift_paths::Chain;

impl SwiftTypes<'_> {
    /// Whether `path` is `owner` behind one module qualifier (fork `moduleQualified`): `Vapor::HTTPStatus` for
    /// `HTTPStatus`, where `Vapor` names no project Swift type.
    pub fn module_qualified(&self, owner: &str, path: &str) -> bool {
        let Some(head) = path.strip_suffix(owner).and_then(|h| h.strip_suffix("::")) else {
            return false;
        };
        !head.contains("::")
            && !self
                .ctx
                .get_nodes_by_name(head)
                .iter()
                .any(|n| n.language == Language::Swift && is_type_kind(n.kind))
    }
}

impl SwiftTypes<'_> {
    /// Whether a member's owner path names the type at `path`, as written or module-qualified (`extension Kit.Tool`)
    /// (fork `isPath`).
    pub fn is_path(&self, owner: &str, path: &str) -> bool {
        owner == path || self.module_qualified(path, owner)
    }
}

impl SwiftTypes<'_> {
    /// The path of the supertype in `chain` that `owner` names (`is_path`), or `None` when it names none (fork
    /// `chainKey`).
    pub fn chain_key(&self, owner: &str, chain: &Chain) -> Option<String> {
        chain
            .iter()
            .map(|(p, _)| p)
            .find(|p| self.is_path(owner, p))
            .cloned()
    }
}
