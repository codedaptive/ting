//! `c_macro_header_renames`: the headers that rename each name by macro, read in one pass.

use std::collections::HashMap;

use crate::index_c_macro_renames::index_c_macro_renames;
use crate::is_c_header_file::is_c_header_file;
use resolve_base_model::context::ResolutionContext;

/// How much header text one pass reads (fork `HEADER_SCAN_BUDGET`, c-macro-renames.ts:38-39: redis has 2 MB of
/// headers, rocksdb 9 MB, betaflight 109 MB). Counted here in bytes where the fork
/// counts UTF-16 units; the two agree on ASCII source.
const HEADER_SCAN_BUDGET: usize = 16_000_000;

/// Each macro name the indexed headers rename, with the headers that rename it, each once, read in the context's file
/// order until the budget is spent (the fork's `byName` from the header pass in `memoFor`, c-macro-renames.ts:58-73).
/// A header that cannot be read costs nothing.
pub(crate) fn c_macro_header_renames(ctx: &dyn ResolutionContext) -> HashMap<String, Vec<String>> {
    let mut by_name: HashMap<String, Vec<String>> = HashMap::new();
    let mut budget = HEADER_SCAN_BUDGET;
    for file in ctx.get_all_files().into_iter().filter(|f| is_c_header_file(f)) {
        if budget == 0 {
            break;
        }
        let Some(source) = ctx.read_file(&file) else {
            continue;
        };
        for (name, _) in index_c_macro_renames(&source) {
            let files = by_name.entry(name).or_default();
            if files.last() != Some(&file) {
                files.push(file.clone());
            }
        }
        budget = budget.saturating_sub(source.len());
    }
    by_name
}
