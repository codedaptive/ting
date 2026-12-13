//! Route nodes for `app.get('/path', ...)`-style Express registrations and references from each to its handler
//! (fork 4fdda779 src/resolution/frameworks/express.ts:193-271).

use crate::chain_routes::chain_routes;
use crate::express_route_node::express_route_node;
use crate::handler_refs::handler_refs;
use crate::scan_call::scan_call;
use resolve_framework_syntax::line_at;
use resolve_framework_syntax::utf16_width;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::Language;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;
use std::sync::LazyLock;

// express.ts:194: the fork's `/\.(m?js|tsx?|cjs)$/`.
const EXTENSIONS: [&str; 5] = [".js", ".mjs", ".cjs", ".ts", ".tsx"];

// express.ts:207. The head up to the path's following comma, not the whole call: the arguments are read with
// `scan_call`, which spans inline handlers a regex cannot. `\b` is ASCII, as in JavaScript.
static HEAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"(?-u:\b)(app|router)\s*\.\s*(get|post|put|patch|delete|all|use)\s*\(\s*['"]([^'"]+)['"]\s*,"#)
        .ok()
});

/// One route per `(app|router).METHOD('/path', ...)` call, then one per link of each `(app|router).route('/path')`
/// chain, with the references of each route's handler in the same order. `use` counts only with a path starting
/// with `/`. Comments are ignored; a `.ts` or `.tsx` file is TypeScript, any other matched one JavaScript
/// (express.ts:746-751). Every node is stamped with `updated_at`.
pub(crate) fn express_routes(file: &str, content: &str, updated_at: i64) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Some(head) = HEAD.as_ref().filter(|_| EXTENSIONS.iter().any(|ext| file.ends_with(ext))) else {
        return result;
    };
    let (language, comments) = if file.ends_with(".ts") || file.ends_with(".tsx") {
        (Language::Typescript, CommentLang::TypeScript)
    } else {
        (Language::Javascript, CommentLang::JavaScript)
    };
    let safe = strip_comments_for_regex(content, comments);
    for caps in head.captures_iter(&safe) {
        let (Some(whole), Some(method), Some(path)) = (caps.get(0), caps.get(2), caps.get(3)) else {
            continue;
        };
        if method.as_str() == "use" && !path.as_str().starts_with('/') {
            continue;
        }
        let line = line_at(&safe, whole.start());
        let width = utf16_width(content, whole.range());
        let node = express_route_node(file, line, method.as_str(), path.as_str(), width, language, updated_at);
        // express.ts:229-233: the head's first `(` opens the call, whose arguments hold the handler.
        let open = whole.as_str().find('(').map(|at| whole.start() + at);
        if let Some((open, call)) = open.and_then(|open| Some((open, scan_call(&safe, open)?))) {
            let args = call.structure.get(1..call.structure.len() - 1).unwrap_or_default();
            result.references.extend(handler_refs(content, &safe, open + 1, args, &node));
        }
        result.nodes.push(node);
    }
    let chains = chain_routes(file, content, &safe, language, updated_at);
    result.nodes.extend(chains.nodes);
    result.references.extend(chains.references);
    result
}
