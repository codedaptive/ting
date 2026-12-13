//! `ts_declared_method`: one of several same-named TS/JS types' declarations of a method, by import or nearness.

use resolve_method_on_type::methods_of;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// How many leading directories `path` shares with `call_dirs`.
fn shared_dirs(path: &str, call_dirs: &[&str]) -> usize {
    let dirs: Vec<&str> = path.split('/').collect();
    let dirs = &dirs[..dirs.len().saturating_sub(1)];
    dirs.iter().zip(call_dirs).take_while(|(a, b)| a == b).count()
}

/// When more than one method `method` is declared directly on a type named `type_name` (kind Method, `r`'s language
/// family, qualified name `type_name::method` or ending `::type_name::method`; fork `tsFieldCall`,
/// `name-matcher.ts:31043-31066`): the one in the `imported` file, else the one whose file shares the most leading
/// directories with `r`'s file, ties broken by the paths' UTF-16 code-unit order (the fork's string comparison),
/// then index order. None when there are fewer than two: the caller's `resolve_method_on_pinned_type`
/// answers those. The candidates are `method_on_type`'s `methods_of`.
pub(crate) fn ts_declared_method(
    type_name: &str,
    method: &str,
    imported: Option<&str>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let declared = methods_of(type_name, method, r, ctx);
    if declared.len() < 2 {
        return None;
    }
    if let Some(own) = imported.and_then(|file| declared.iter().find(|n| n.file_path == file)) {
        return Some(own.clone());
    }
    let call: Vec<&str> = r.file_path.split('/').collect();
    let call_dirs = &call[..call.len().saturating_sub(1)];
    declared.into_iter().min_by(|a, b| {
        shared_dirs(&b.file_path, call_dirs)
            .cmp(&shared_dirs(&a.file_path, call_dirs))
            .then_with(|| a.file_path.encode_utf16().cmp(b.file_path.encode_utf16()))
    })
}
