//! `initializer_of`: a module-level value's initializer, the fork's `initializerOf` (4fdda779
//! const-alias-synthesizer.ts:156-172, with `OPENS_AS_CALL` :68, `OPENS_AS_NO_NAME` :65 and the signature cut :59).

use std::sync::LazyLock;

use regex::Regex;

use resolve_framework_object_literal::match_bracket;
use shared_text::is_js_whitespace as is_js_space;
use resolve_react_bindings::{declaration_text, initializer_at};
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

/// What extraction keeps of an initializer in `signature`, before its `...`, in UTF-16 units (fork :59).
const SIGNATURE_CHARS: usize = 100;

/// The fork's `OPENS_AS_CALL` (:68): `createIcon(`, `nls.localize(`, `register<State>(`, the paren an initializer's
/// call opens with. `\w` is ASCII and `[[\s\x{FEFF}]&&[^\x{85}]]` is JavaScript's `\s`, as in the fork.
static OPENS_AS_CALL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_$.]+(?:<[^(]*>)?[[\s\x{FEFF}]&&[^\x{85}]]*\("));

/// The fork's `OPENS_AS_NO_NAME` (:65): an initializer that opens as an object, an array, a string, a number or a
/// `new`, which is no name.
fn opens_as_no_name(kept: &str) -> bool {
    kept.starts_with(['{', '[', '\'', '"', '`'])
        || kept.starts_with(|c: char| c.is_ascii_digit())
        || kept.strip_prefix("new").and_then(|rest| rest.chars().next()).is_some_and(is_js_space)
}

/// A module-level value's initializer (fork `initializerOf`, :156-172): what extraction kept in its `= …` signature,
/// or the declaration itself where it kept only the start (an initializer of `SIGNATURE_CHARS` or more ending in
/// `...`). `None` for a member (its qualified name is not its name), no `= ` signature, an initializer that opens as
/// no name, or a cut-off one that opens as a call whose paren the kept text does not close: its arguments are no
/// reason to open the file. The declarator's text opens with its name, so the name's byte length is the offset the
/// fork's UTF-16 `name.length` is, whatever letters it has.
pub(crate) fn initializer_of(value: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    if value.qualified_name != value.name {
        return None;
    }
    let kept = value.signature.as_deref()?.strip_prefix("= ")?;
    if opens_as_no_name(kept) {
        return None;
    }
    if kept.encode_utf16().count() < SIGNATURE_CHARS || !kept.ends_with("...") {
        return Some(kept.to_string());
    }
    if let Some(call) = OPENS_AS_CALL.as_ref().ok().and_then(|re| re.find(kept)) {
        match_bracket(kept, call.end() - 1)?;
    }
    let code = strip_comments_for_regex(&declaration_text(value, ctx), CommentLang::TypeScript);
    let at = initializer_at(&code, value.name.len())?;
    Some(code[at..].to_string())
}
