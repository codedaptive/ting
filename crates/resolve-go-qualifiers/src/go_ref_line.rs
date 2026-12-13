//! `go_ref_line`: the line a Go reference is written on, and its column there in bytes.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

use resolve_go_packages::GoPackages;
use ::resolve_base::source_text::rust_byte_column;

/// The text of `r`'s line (1-based) and `r`'s column as a byte offset into it: the index stores columns in UTF-16
/// units, and Rust indexes text by bytes. `None` when the file cannot be read or has no such line.
pub(crate) fn go_ref_line(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    packages: &GoPackages,
) -> Option<(String, usize)> {
    let lines = packages.lines(ctx, &r.file_path)?;
    let line = lines.get(usize::try_from(r.line.checked_sub(1)?).ok()?)?;
    Some((line.clone(), rust_byte_column(line, r.column)))
}
