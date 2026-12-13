//! `pascal_project_files`: the project's files by their lowercased base name.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;

use resolve_pascal_outline::PascalMemo;

/// Every indexed file keyed by its base name lowercased (`mormot.core.os.posix.inc`), in the context's order, read
/// once per run (the fork's `projectFiles().byName`, pascal-scope.ts:952-968).
pub(crate) fn pascal_project_files<'m>(ctx: &dyn ResolutionContext, memo: &'m PascalMemo) -> &'m HashMap<String, Vec<String>> {
    memo.project_files.get_or_init(|| {
        let mut by_name: HashMap<String, Vec<String>> = HashMap::new();
        for file in ctx.get_all_files() {
            let base = file[file.rfind('/').map_or(0, |cut| cut + 1)..].to_lowercase();
            by_name.entry(base).or_default().push(file);
        }
        by_name
    })
}
