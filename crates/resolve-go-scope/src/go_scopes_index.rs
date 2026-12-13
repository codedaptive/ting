//! `GoScopes::index`.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;

use crate::blank_go_code::blank_go_code;
use crate::read_go_scopes::read_go_scopes;
use crate::go_scope_index::GoScopeIndex;
use crate::go_scopes::GoScopes;

/// Files a pass keeps indexed at once (fork `src/resolution/name-matcher.ts:3416`).
const MAX_FILES: usize = 64;

impl GoScopes {
    /// `file`'s scope index, read, blanked and indexed on first use; `None` for a file that cannot be read (fork
    /// `goScopeIndex`, `src/resolution/name-matcher.ts:3408-3419`). Line ends `\r\n` read as `\n`. With 64 files
    /// cached, a new one evicts the oldest.
    pub fn index(&self, ctx: &dyn ResolutionContext, file: &str) -> Option<Rc<GoScopeIndex>> {
        if let Some(hit) = self.indexes.borrow().get(file) {
            return hit.clone();
        }
        let index = ctx
            .read_file(file)
            .map(|text| Rc::new(read_go_scopes(&blank_go_code(&text.replace("\r\n", "\n")))));
        let mut order = self.order.borrow_mut();
        let mut indexes = self.indexes.borrow_mut();
        if order.len() >= MAX_FILES {
            if let Some(oldest) = order.pop_front() {
                indexes.remove(&oldest);
            }
        }
        order.push_back(file.to_string());
        indexes.insert(file.to_string(), index.clone());
        index
    }
}
