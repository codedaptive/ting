//! Text transformations used by both the kernel and grammar recovery.

use std::borrow::Cow;

mod c;
mod cpp;
mod csharp;
mod kotlin;

/// Run a pass at UTF-16 offsets and borrow the original when its units are unchanged.
pub(crate) fn rewrite(source: &str, pass: impl FnOnce(&[u16]) -> Vec<u16>) -> Cow<'_, str> {
    let units: Vec<u16> = source.encode_utf16().collect();
    let out = pass(&units);
    if out == units {
        Cow::Borrowed(source)
    } else {
        Cow::Owned(String::from_utf16_lossy(&out))
    }
}

/// Prepare C declarations and macros for the grammar.
pub fn c(source: &str) -> Cow<'_, str> {
    rewrite(source, c::pre_parse_c)
}

/// Prepare C++ declarations, applying Metal and CUDA rules according to the file path and text.
pub fn cpp<'a>(source: &'a str, file_path: &str) -> Cow<'a, str> {
    rewrite(source, |units| cpp::pre_parse_cpp(units, file_path))
}

/// Keep every conditional branch visible to the C# grammar.
pub fn csharp(source: &str) -> Cow<'_, str> {
    rewrite(source, csharp::blank_csharp_directives)
}

/// Rewrite newer Kotlin syntax while preserving the grammar's source positions.
pub fn kotlin(source: &str) -> Cow<'_, str> {
    rewrite(source, kotlin::pre_parse_kotlin)
}

mod selection;
pub use selection::pre_parse;
