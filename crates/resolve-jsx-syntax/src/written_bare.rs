//! `written_bare`: whether code writes a name outside a tag (4fdda779 callback-synthesizer.ts:2262-2274).

use crate::byte_at::byte_at;
use crate::is_id_char::is_id_char;
use crate::pos::pos;
use crate::occurrences::occurrences;

/// Whether `src` writes `name` other than in a tag (`<Name`, `</Name`): a parent binds a name only where it
/// writes it bare (`const Content =`, `(Widget) =>`), so the check for that runs only on these.
pub fn written_bare(src: &str, name: &str) -> bool {
    occurrences(src, name, 0, src.len()).any(|at| {
        let at = pos(at);
        let before = byte_at(src, at - 1);
        let whole = !is_id_char(before) && !is_id_char(byte_at(src, at + pos(name.len())));
        let in_tag = before == Some(b'<') || (before == Some(b'/') && byte_at(src, at - 2) == Some(b'<'));
        whole && !in_tag
    })
}
