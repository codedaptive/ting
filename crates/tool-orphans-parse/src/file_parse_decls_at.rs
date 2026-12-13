//! `FileParse::decls_at`: the declarations at one position.

use super::{Decl, FileParse};

impl FileParse {
    /// The declarations at 0-based row `row` named `name`, narrowed to those starting at column `col` when it is
    /// given (`None`: any column), in the order the parse found them.
    pub fn decls_at(&self, row: u32, col: Option<u32>, name: &str) -> Vec<&Decl> {
        self.decls
            .get(&(row, name.to_string()))
            .into_iter()
            .flatten()
            .filter(|d| col.is_none_or(|c| d.col == c))
            .collect()
    }
}
