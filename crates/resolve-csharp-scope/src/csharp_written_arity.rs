//! `csharp_written_arity`: how many type arguments a C# type name is written with.

use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;

/// Fork `csharpWrittenArity` (`name-matcher.ts:8223-8241`): how many type arguments the type `r` names is written
/// with on its line, from its column on: 2 for `Cache<string, List<int>>`, 0 for none (or when the name is not on the
/// line), `None` when the list does not close on the line. The file is read through `memo`.
pub(crate) fn csharp_written_arity(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<usize> {
    let name = r.reference_name.rsplit('.').next().unwrap_or_default();
    let file = memo.file(ctx, &r.file_path);
    let line = r
        .line
        .checked_sub(1)
        .and_then(|i| file.as_deref()?.lines.get(usize::try_from(i).ok()?))
        .map_or("", String::as_str);
    let from = rust_byte_column(line, r.column);
    let Some(at) = line[from..].find(name).map(|found| from + found) else {
        return Some(0);
    };
    let rest = line[at + name.len()..].trim_start_matches(' ');
    if !rest.starts_with('<') {
        return Some(0);
    }
    let mut depth = 0usize;
    let mut args = 1;
    for c in rest.bytes() {
        match c {
            b'<' | b'(' | b'[' => depth += 1,
            b'>' | b')' | b']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(args);
                }
            }
            b',' if depth == 1 => args += 1,
            _ => {}
        }
    }
    None
}
