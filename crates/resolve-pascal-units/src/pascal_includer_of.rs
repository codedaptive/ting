//! `pascal_includer_of`: the Pascal file that includes an include file.

use resolve_base_model::context::ResolutionContext;

use crate::pascal_includes_of::pascal_includes_of;
use crate::pascal_source_files::pascal_source_files;
use resolve_pascal_outline::PascalMemo;

/// How many of the forty Pascal sources nearest an include file are read for its includer (pascal-scope.ts:944).
const CANDIDATES: usize = 40;

/// Of the forty Pascal sources nearest `inc_file`, the first whose includes name it (the fork's `includerOf`,
/// pascal-scope.ts:931-948). Nearest means sharing more of its path, the shared directories counting first: the longer
/// common directory prefix comes first, and among equals the longer shared start, so the file named most like it
/// (`mormot.core.os.pas` for `mormot.core.os.posix.inc`) leads. The fork scores `lastIndexOf('/') * 1000 + shared`; the pair (directory end, shared)
/// orders the same for paths under a thousand characters.
pub(crate) fn pascal_includer_of(inc_file: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<String> {
    let hit = memo.includers.borrow().get(inc_file).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let mut candidates: Vec<(&String, (usize, usize))> = pascal_source_files(ctx, memo)
        .iter()
        .filter(|f| *f != inc_file)
        .map(|f| (f, shared_prefix(f, inc_file)))
        .collect();
    candidates.sort_by(|a, b| b.1.cmp(&a.1));
    let includer = candidates
        .into_iter()
        .take(CANDIDATES)
        .find(|(f, _)| pascal_includes_of(f, ctx, memo).iter().any(|inc| inc == inc_file))
        .map(|(f, _)| f.clone());
    memo.includers.borrow_mut().insert(inc_file.to_string(), includer.clone());
    includer
}

/// One past the last `/` within the shared start of the two paths (0 for none), and that start's length.
fn shared_prefix(file: &str, inc_file: &str) -> (usize, usize) {
    let n = file.bytes().zip(inc_file.bytes()).take_while(|(a, b)| a == b).count();
    let dir = file.as_bytes()[..n].iter().rposition(|&b| b == b'/').map_or(0, |at| at + 1);
    (dir, n)
}
