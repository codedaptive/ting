//! `GoMemo::package_clause`.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;

use crate::go_memo::GoMemo;

impl GoMemo {
    /// The name `file`'s `package` clause gives its package (`shared_files::go_package_clause`); `None` for a file that
    /// cannot be read or has no clause. Memoised per file, a `None` included, as the fork's `goPackageClause` is
    /// (`src/resolution/name-matcher.ts:26367-26393`); the clause itself is read by `shared_files::go_package_clause`,
    /// which strips every comment before the clause (the fork's reader skips only whole block-comment lines).
    pub fn package_clause(&self, ctx: &dyn ResolutionContext, file: &str) -> Option<Rc<str>> {
        if let Some(hit) = self.package_clauses.borrow().get(file) {
            return hit.clone();
        }
        let found = ctx
            .read_file(file)
            .and_then(|source| shared_files::go_package_clause(&source))
            .map(Rc::from);
        self.package_clauses.borrow_mut().insert(file.to_string(), found.clone());
        found
    }
}
