//! `ts_returns_its_argument`: whether a TS method's declaration says it returns its one argument.

use crate::is_ts_token_char::is_ts_token_char;
use crate::ts_declaration_head::ts_declaration_head;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use regex::Regex;
use std::sync::LazyLock;

// Fork `TS_PASS_THROUGH_SIGNATURE`, `name-matcher.ts:30721`: `(o: T): T` as the TS extractor writes a signature, one
// parameter and the type returned captured. JavaScript's ASCII `\w` is written out. A compile error reads no
// signature.
static PASS_THROUGH: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"^\(\s*[0-9A-Za-z_$]+\s*:\s*([A-Za-z_$][0-9A-Za-z_$]*)\s*\)\s*:\s*([A-Za-z_$][0-9A-Za-z_$]*)$")
});

/// Whether `head` names `name` with `param` as its first type parameter, `name<T` or `name<const T`, at a place no
/// token character precedes (fork :30735). The regex crate has no lookbehind, so each start is checked by hand and the
/// pattern anchored there.
fn declares_type_parameter(head: &str, name: &str, param: &str) -> bool {
    let pattern = format!(r"^{}\s*<\s*(?:const\s+)?{}(?-u:\b)", regex::escape(name), regex::escape(param));
    let Ok(re) = Regex::new(&pattern) else {
        return false;
    };
    head.char_indices()
        .filter(|&(i, _)| !head[..i].chars().next_back().is_some_and(is_ts_token_char))
        .any(|(i, _)| re.is_match(&head[i..]))
}

/// Whether the TS method `method` returns its argument as far as its declaration says (fork `tsReturnsItsArgument`,
/// `name-matcher.ts:30729-30736`): its signature is `(o: T): T`, the parameter's type the type returned, and `T` is a
/// type parameter of the method's own, written `name<T` in its head (`ts_declaration_head`; vscode's
/// `_register<T extends IDisposable>(o: T): T`). False when the file cannot be read.
pub(crate) fn ts_returns_its_argument(method: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some(sig) = PASS_THROUGH
        .as_ref()
        .ok()
        .and_then(|re| re.captures(method.signature.as_deref().unwrap_or("").trim()))
    else {
        return false;
    };
    let (param, returned) = (&sig[1], &sig[2]);
    param == returned
        && ts_declaration_head(method, ctx).is_some_and(|head| declares_type_parameter(&head, &method.name, param))
}
