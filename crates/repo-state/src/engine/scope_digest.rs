use std::path::Path;

use crate::commit::{commit_scope_digest_with_facts, scope_rules};
use crate::Vcs;

pub fn scope_digest(vcs: &dyn Vcs, root: &Path) -> String {
    commit_scope_digest_with_facts(&scope_rules(vcs, root, None), |name| std::fs::read(root.join(name)).ok())
}
