//! `object_members`: the fork's `objectMembers` (`src/extraction/vue-options-api.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::is_js_space;
use ::source_files::js::js_regex;
use super::{match_close, member_end, member_head, MemberKey, RawMember};

/// Separators, spaces and comments between members.
static GAP: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^(?:\s|,|//[^\n]*|/\*[\s\S]*?\*/)+", ""));

/// The named members, in order, of the object literal whose `{` is at `open` in the script (`units`, and its
/// `js_view` `view`): each from its head (`member_head`) to its `member_end`, its value after a `:` (or right
/// after the key of a method shorthand). A computed key's brackets are stepped over and the member is kept
/// nameless, so dropped, as a spread is; a place no head matches is passed one unit at a time. A string or group
/// that never ends stops the list there; an object that never closes has no members.
pub(crate) fn object_members(units: &[u16], view: &[u8], open: usize) -> Vec<RawMember> {
    let mut out = Vec::new();
    let (Some(gap), Some(close)) = (GAP.as_ref(), match_close(view, open)) else { return out };
    let mut i = open + 1;
    while i < close {
        if let Some(m) = gap.find(&view[i..close]) {
            i += m.end();
            continue;
        }
        let start = i;
        let Some((len, key)) = member_head(units, view, i, close) else {
            i += 1;
            continue;
        };
        let mut j = i + len;
        if key == MemberKey::Computed {
            let Some(key_close) = match_close(view, j - 1) else { return out };
            j = key_close + 1;
        }
        let Some(k) = member_end(view, j, close) else { return out };
        let rest = view.get(j..k).unwrap_or_default();
        let spaces = rest.iter().take_while(|&&b| is_js_space(b)).count();
        let colon = rest.get(spaces) == Some(&b':');
        if let MemberKey::Named(name) = key {
            out.push(RawMember {
                name,
                start,
                value_at: if colon { j + spaces + 1 } else { j },
                end: k,
                shorthand: !colon && rest.get(spaces) == Some(&b'('),
            });
        }
        i = k + 1;
    }
    out
}
