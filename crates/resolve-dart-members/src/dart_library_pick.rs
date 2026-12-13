//! `dart_library_pick`: of same-named top-level Dart declarations, the one the call's library holds.

use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use std::collections::HashSet;
use resolve_dart_locals::dart_code_of;

/// Of `nodes`, the one the library of `r`'s file holds (fork `dartLibraryPick`, `name-matcher.ts:5935-5942`): one in
/// its own file first, then the only one in another file of its library (`dart_library_files`, a `part`:
/// riverpod_generator's `depFamilyProvider` in `missing_dependencies.g.dart`), else the only node there is; `None`
/// when that leaves several or none.
pub fn dart_library_pick(
    nodes: &[Node],
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Node> {
    if let Some(own) = nodes.iter().find(|n| n.file_path == r.file_path) {
        return Some(own.clone());
    }
    let library = dart_library_files(&r.file_path, ctx, memo);
    let shared: Vec<&Node> = nodes.iter().filter(|n| library.contains(&n.file_path)).collect();
    match (shared.as_slice(), nodes) {
        ([one], _) => Some((*one).clone()),
        (_, [only]) => Some(only.clone()),
        _ => None,
    }
}

/// The files of `file_path`'s library (fork `dartLibraryFiles`, `name-matcher.ts:5945-5954`): itself, its `part`s,
/// and the file it is `part of` with that file's parts, as `dart_code_of` reads them. Only a `part of` written with
/// a URI names its parent; one written with a library name (`part of example;`) leaves the file alone in its set, as
/// the fork's `dartCodeOf` reads only quoted URIs (`name-matcher.ts:5469-5470`).
pub(crate) fn dart_library_files(file_path: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> HashSet<String> {
    let mut files = HashSet::from([file_path.to_owned()]);
    let Some(code) = dart_code_of(file_path, ctx, memo) else {
        return files;
    };
    files.extend(code.parts.iter().cloned());
    if let Some(parent) = &code.part_of {
        files.insert(parent.clone());
        files.extend(dart_code_of(parent, ctx, memo).into_iter().flat_map(|parent| parent.parts.clone()));
    }
    files
}
