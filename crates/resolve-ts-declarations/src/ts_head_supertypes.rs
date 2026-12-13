//! `ts_head_supertypes`: the supertypes a TS/JS class or interface head names, as written.

use resolve_rank::ts_class_head;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_model::Node;

/// A supertype written as a name or a dotted name; JavaScript's ASCII `\w` is written out.
const NAME: &str = r"^[A-Za-z_$][0-9A-Za-z_$]*(?:\.[A-Za-z_$][0-9A-Za-z_$]*)*$";

/// What `cls`'s head (`ts_class_head`) names after `extends` (an interface may extend several), then after
/// `implements`, each comma-separated part trimmed and as written: `Disposable`, `lsp.Emitter` (fork
/// `tsHeadSupertypes`, `name-matcher.ts:30523-30540`). A clause runs from its keyword to the next `extends` or
/// `implements` or the head's end, keywords matched at ASCII word boundaries as JS's `\b` does. None when an
/// `extends` part is not a name, as a mixin call `Base(Mixin)`; an `implements` part that is not a name is skipped.
pub fn ts_head_supertypes(cls: &Node, ctx: &dyn ResolutionContext) -> Option<Vec<String>> {
    let head = ts_class_head(&file_lines(ctx, &cls.file_path).unwrap_or_default(), cls);
    let name = cached_regex(NAME)?;
    let mut out = Vec::new();
    for keyword in ["extends", "implements"] {
        let clause = cached_regex(&format!(
            r"(?-u:\b){keyword}(?-u:\b)((?s:.)*?)(?:(?-u:\b)(?:extends|implements)(?-u:\b)|$)"
        ))?;
        let Some(found) = clause.captures(&head).and_then(|c| c.get(1)) else {
            continue;
        };
        for part in found.as_str().split(',').map(str::trim) {
            if name.is_match(part) {
                out.push(part.to_string());
            } else if keyword == "extends" {
                return None;
            }
        }
    }
    Some(out)
}
