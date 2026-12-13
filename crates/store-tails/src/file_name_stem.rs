//! `file_name_stem`: the stem shared by path tails and import retry keys.

/// A name up to its first dot after its first character: `b.dart` gives `b`, `types.d.ts` gives `types`, and
/// `.eslintrc.js` gives `.eslintrc`. Empty and dot-only stems are not rejected; `path_stem` rejects them.
pub(super) fn file_name_stem(name: &str) -> &str {
    match name.char_indices().skip(1).find(|&(_, c)| c == '.') {
        Some((dot, _)) => &name[..dot],
        None => name,
    }
}
