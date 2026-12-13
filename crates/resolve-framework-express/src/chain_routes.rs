//! Route nodes for the chained form `router.route('/:id').get(show).put(update)` (fork 4fdda779
//! src/resolution/frameworks/express.ts:235-269).

use crate::express_route_node::express_route_node;
use crate::handler_refs::handler_refs;
use crate::scan_call::scan_call;
use resolve_framework_syntax::line_at;
use resolve_framework_syntax::utf16_width;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::Language;
use regex::Regex;
use std::sync::LazyLock;

// express.ts:238. `\b` is ASCII, as in JavaScript.
static CHAIN_HEAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"(?-u:\b)(?:app|router)\s*\.\s*route\s*\(\s*['"]([^'"]+)['"]\s*\)"#).ok()
});

// express.ts:243.
static LINK: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*\.\s*(get|post|put|patch|delete|all)\s*\(").ok());

// express.ts:243: a link is looked for in the next 64 UTF-16 units only.
const LINK_WINDOW: usize = 64;

/// One route per `.method(...)` link after each `(app|router).route('/path')`, until the first text that is not
/// such a link or a call that never closes. Each sits at the line of its link's `(` and spans the link's text;
/// its handler's references follow it. `safe` is `content` with comments blanked, byte for byte. Every node is
/// stamped with `updated_at`.
pub(crate) fn chain_routes(
    file: &str,
    content: &str,
    safe: &str,
    language: Language,
    updated_at: i64,
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let (Some(chain_head), Some(link)) = (CHAIN_HEAD.as_ref(), LINK.as_ref()) else {
        return result;
    };
    for caps in chain_head.captures_iter(safe) {
        let (Some(whole), Some(path)) = (caps.get(0), caps.get(1)) else {
            continue;
        };
        let mut at = whole.end();
        while let Some(caps) = link.captures(link_window(safe, at)) {
            let (Some(link_text), Some(method)) = (caps.get(0), caps.get(1)) else {
                break;
            };
            let open = at + link_text.end() - 1;
            let Some(call) = scan_call(safe, open) else {
                break;
            };
            let width = utf16_width(content, at..at + link_text.end());
            let line = line_at(safe, open);
            let node = express_route_node(file, line, method.as_str(), path.as_str(), width, language, updated_at);
            let args = call.structure.get(1..call.structure.len() - 1).unwrap_or_default();
            result.references.extend(handler_refs(content, safe, open + 1, args, &node));
            result.nodes.push(node);
            at = call.close + 1;
        }
    }
    result
}

/// `safe` from `at` for at most `LINK_WINDOW` UTF-16 units, cut before a character that would cross the limit.
fn link_window(safe: &str, at: usize) -> &str {
    let rest = safe.get(at..).unwrap_or_default();
    let mut units = 0;
    let end = rest
        .char_indices()
        .find(|(_, c)| {
            units += c.len_utf16();
            units > LINK_WINDOW
        })
        .map_or(rest.len(), |(i, _)| i);
    &rest[..end]
}
