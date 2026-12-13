//! `scan_statements`: the fork's statement loop in `MyBatisExtractor.extractMapper`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::index_of;
use ::source_files::js::is_js_space;
use ::source_files::js::js_regex;
use super::{MapperRoot, Statement};

/// The opening half of the fork's `<(verbs)\b([^>]*)>([\s\S]*?)</\1\s*>`; the backreference half is `close_tag`.
static MYBATIS_OPEN: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"<(select|insert|update|delete|sql)\b([^>]*)>", ""));
/// iBatis 2 adds the generic `<statement>` and `<procedure>` verbs.
static IBATIS_OPEN: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"<(select|insert|update|delete|sql|statement|procedure)\b([^>]*)>", ""));

/// Every statement element in `root`'s body of `view` (the comment-stripped text's `js_view`), in order, as the
/// fork's global regex finds them: at each place an opening tag matches, the element runs to the first closing tag
/// of the same verb within the body (`</verb`, spaces, `>`); an opening tag with none is passed over and the search
/// goes on one unit later, and after a match it goes on past the match. Statements do not nest.
pub(crate) fn scan_statements(view: &[u8], root: &MapperRoot) -> Vec<Statement> {
    let mut out = Vec::new();
    let open = if root.ibatis { &IBATIS_OPEN } else { &MYBATIS_OPEN };
    let (Some(open), Some(body)) = (open.as_ref(), view.get(root.body_start..root.body_end)) else { return out };
    let mut pos = 0;
    while let Some(caps) = open.captures_at(body, pos) {
        let (Some(whole), Some(verb), Some(attrs)) = (caps.get(0), caps.get(1), caps.get(2)) else { break };
        let Some((close_at, end)) = close_tag(body, verb.as_bytes(), whole.end()) else {
            pos = whole.start() + 1;
            continue;
        };
        let base = root.body_start;
        out.push(Statement {
            verb: String::from_utf8_lossy(verb.as_bytes()).into_owned(),
            span: base + whole.start()..base + end,
            attrs: base + attrs.start()..base + attrs.end(),
            body: base + whole.end()..base + close_at,
        });
        pos = end;
    }
    out
}

/// The first `</verb\s*>` in `body` at or after `from`: where it starts and where it ends.
fn close_tag(body: &[u8], verb: &[u8], from: usize) -> Option<(usize, usize)> {
    let mut at = from;
    loop {
        let start = index_of(body, b"</", at)?;
        let after = start + 2;
        if body[after..].starts_with(verb) {
            let mut i = after + verb.len();
            while i < body.len() && is_js_space(body[i]) {
                i += 1;
            }
            if body.get(i) == Some(&b'>') {
                return Some((start, i + 1));
            }
        }
        at = start + 1;
    }
}
