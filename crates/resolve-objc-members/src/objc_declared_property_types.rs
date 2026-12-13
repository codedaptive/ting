//! `objc_declared_property_types`: the classes the `@property … Type *name` declarations of a name give.

use std::sync::OnceLock;

use regex::Regex;

use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::NodeKind;

/// The classes the project's Objective-C `@property … Type *name` declarations of `name` give, each once, in node
/// order (fork `objcPropertyTypes`, name-matcher.ts:8452-8462): each property node named `name` has its declaration
/// line read for `@property`, an optional attribute list, a capitalized type, optional protocol or generic arguments,
/// `*`, an optional `_Nullable` / `_Nonnull`, then `name` as a whole word, the whitespace between them being
/// JavaScript's `\s` (U+FEFF counts, U+0085 does not). Separate from `objc_property_type`, which reads
/// a property of the class around a call.
pub fn objc_declared_property_types(name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut types: Vec<String> = Vec::new();
    for decl in ctx.get_nodes_by_name(name) {
        if decl.kind != NodeKind::Property || decl.language != Language::Objc {
            continue;
        }
        let Some(text) = ctx.read_file(&decl.file_path) else {
            continue;
        };
        let line = text
            .split('\n')
            .nth((decl.start_line as usize).saturating_sub(1))
            .unwrap_or("");
        if let Some(ty) = declared_type(line, name) {
            if !types.contains(&ty) {
                types.push(ty);
            }
        }
    }
    types
}

/// The type the fork's per-name pattern captures in `line`. The fork builds `@property…NAME\b` from the name; here
/// one compiled pattern, anchored at the end, is tried on the text before each whole-word `name` in the line, and the
/// match that starts first wins, as the fork's leftmost match does. A capture of the word after `*` compared with
/// `name` would differ where the fork backtracks (a property named `_Nullable`, or a later `@property` on the line).
/// Whitespace is JavaScript's `\s` (U+FEFF counts, U+0085 does not).
fn declared_type(line: &str, name: &str) -> Option<String> {
    static DECL: OnceLock<Regex> = OnceLock::new();
    let decl = DECL.get_or_init(|| {
        // The fork's `\s` is JavaScript's (as `crate::is_js_space`): U+FEFF is a
        // space and U+0085 is not, where the `regex` crate's `\s` is Unicode White_Space.
        let pattern = r"@property\s*(?:\([^)]*\)\s*)?([A-Z][A-Za-z0-9_]*)\s*(?:<[^;]*>\s*)?\*\s*(?:_Nullable\s+|_Nonnull\s+)?\z"
            .replace(r"\s", r"[\s\x{FEFF}&&[^\x{85}]]");
        Regex::new(&pattern).expect("the property declaration pattern is a valid regex")
    });
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    // Every start, overlapping ones included: in `aaa` the fork's `aa\b` matches at the second `a`.
    (0..line.len())
        .filter(|&at| line.is_char_boundary(at) && line[at..].starts_with(name))
        .filter(|&at| !line[at + name.len()..].starts_with(is_word))
        .filter_map(|at| decl.captures(&line[..at]))
        .filter_map(|caps| Some((caps.get(0)?.start(), caps.get(1)?.as_str().to_string())))
        .min_by_key(|(start, _)| *start)
        .map(|(_, ty)| ty)
}
