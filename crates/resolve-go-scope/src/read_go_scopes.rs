//! `read_go_scopes`: index a blanked Go file's blocks and declared names.

use std::cell::RefCell;
use std::collections::HashMap;

use resolve_go_declarations::{go_func_params, go_short_decls, go_var_decls};
use crate::go_scope_index::GoScopeIndex;

/// Reads `code`, Go source already through `blank_go_code` (fork `readGoScopes`,
/// `src/resolution/name-matcher.ts:3425-3527`): where each line starts, every brace with the block open after it,
/// each `{`'s `}`, and the names declared by `:=`, `var` / `const` and every `func`'s parameter lists.
pub(crate) fn read_go_scopes(code: &str) -> GoScopeIndex {
    let line_starts = std::iter::once(0).chain(code.match_indices('\n').map(|(i, _)| i + 1)).collect();
    let mut events = Vec::new();
    let mut open = Vec::new();
    let mut close = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();
    for (i, c) in code.bytes().enumerate() {
        match c {
            b'{' => stack.push(i),
            b'}' => {
                if let Some(at) = stack.pop() {
                    close.insert(at, i);
                }
            }
            _ => continue,
        }
        events.push(i);
        open.push(stack.last().copied());
    }
    let mut decls = HashMap::new();
    go_short_decls(code, &mut decls);
    go_var_decls(code, &mut decls);
    go_func_params(code, &mut decls);
    GoScopeIndex { code: code.to_string(), line_starts, events, open, close, decls, scopes: RefCell::default() }
}
