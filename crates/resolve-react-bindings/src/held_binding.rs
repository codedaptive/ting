//! `held_binding`: the binding a value holds and nothing more (4fdda779 frameworks/react.ts:860-871).

use std::sync::LazyLock;

use ::resolve_base_model::context::ResolutionContext;
use ::shared::Node;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;

use crate::declaration_text::declaration_text;
use crate::initializer_at::initializer_at;
use crate::js_regex::js_regex;
use crate::statement_end::statement_end;

static HELD: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^\s*([A-Za-z_$][\w$]*)\s*(?:$|(?:as|satisfies)\s)"));

/// `AvatarWithHoverCard` of outline's `const Avatar = AvatarWithHoverCard`, past a type assertion (`= Page as FC`);
/// `None` for any other initializer, and for one that holds the value's own name.
pub fn held_binding(value: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let code = strip_comments_for_regex(&declaration_text(value, ctx), CommentLang::TypeScript);
    let init = initializer_at(&code, value.name.len())?;
    let held = HELD
        .as_ref()
        .ok()?
        .captures(&code[init..statement_end(&code, init, false)])?;
    (held[1] != value.name).then(|| held[1].to_string())
}
