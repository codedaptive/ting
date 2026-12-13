//! `is_ident_start`: the fork's `[A-Za-z_$]`.

/// Whether `b` can start a Dart identifier, the fork's `[A-Za-z_$]` (`dart-local-scope.ts:270`, `319`, `344`).
pub(crate) fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'$'
}
