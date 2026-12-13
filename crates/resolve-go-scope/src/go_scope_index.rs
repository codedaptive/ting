//! `GoScopeIndex`: a Go file's blocks and the names its functions declare.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use resolve_go_declarations::GoDecl;

/// What `read_go_scopes` reads from one blanked Go file (fork `GoScopeIndex`, `src/resolution/name-matcher.ts:
/// 3304-3317`; its `generic` flag is `GoMemo`'s `generic_files`). Offsets are bytes into `code`.
pub struct GoScopeIndex {
    /// The source, comments and string contents blanked, offsets kept.
    pub code: String,
    /// The offset each line starts at, the first line at index 0.
    pub line_starts: Vec<usize>,
    /// Offsets of every `{` and `}`, in order.
    pub events: Vec<usize>,
    /// Per event: the innermost block still open after it (its `{` offset), `None` at the top level.
    pub open: Vec<Option<usize>>,
    /// Per `{` offset: its matching `}` offset.
    pub close: HashMap<usize, usize>,
    /// Per name: every declaration of it.
    pub decls: HashMap<String, Vec<GoDecl>>,
    /// Per name, read on demand: where each declaration binds it, as `(start, end, declaration)`.
    pub scopes: RefCell<HashMap<String, Rc<Vec<(usize, usize, GoDecl)>>>>,
}
