//! `ref_line`: the line a reference is written on, and its column there in bytes.

use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;

/// The text of `r`'s line (1-based, without its `\r`) and `r`'s column as a byte offset into it: the index stores
/// columns in UTF-16 units, as the fork's string indexing reads them, and Rust indexes text by bytes. The file is read
/// through `memo`, once per resolver. `None` when the file cannot be read or has no such line (fork
/// `name-matcher.ts:4542-4544`).
pub fn ref_line(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<(String, usize)> {
    let file = memo.file(ctx, &r.file_path)?;
    let line = file.lines.get(usize::try_from(r.line.checked_sub(1)?).ok()?)?;
    Some((line.clone(), rust_byte_column(line, r.column)))
}
