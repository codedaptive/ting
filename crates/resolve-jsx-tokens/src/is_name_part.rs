//! Whether a char belongs to a JSX name (4fdda779 jsx-code.ts:63-64).

use crate::is_id_part::is_id_part;

/// A JSX name's characters: an identifier's, and the `-`, `.` and `:` between its parts.
pub(crate) fn is_name_part(c: u32) -> bool {
    is_id_part(c) || c == 45 || c == 46 || c == 58
}
