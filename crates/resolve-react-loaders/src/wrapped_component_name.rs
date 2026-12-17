//! `wrapped_component_name`: the component a wrapper component's declaration hands its rendering to (4fdda779
//! frameworks/react.ts:888-907).

use std::sync::LazyLock;

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};
use regex::Regex;

use resolve_react_bindings::declaration_text;
use resolve_react_bindings::initializer_at;
use resolve_react_bindings::is_pascal_case;
use resolve_react_bindings::js_regex;
use shared_text::trim_js_whitespace as js_trim;
use resolve_react_bindings::statement_end;
use crate::wrapped_name::wrapped_name;

static STYLED: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^styled\s*\(\s*([A-Za-z_$][\w$]*)\s*[,)]"));
static MEMO: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^(?:React\s*\.\s*)?(?:memo|forwardRef)\b"));

/// What `styled(…)` is given (outline's `styled(ActionButton)`, whatever `.attrs(…)`, type arguments or template
/// follow), or what a `memo` or `forwardRef` call wraps (`memo(Button)`, `React.memo(Row, areEqual)`,
/// `memo(forwardRef(Input))`). React renders it whenever it renders the wrapper. `None` for a wrapper of an element
/// (`styled.div`, `styled('a')`), for one around an inline render function, and for a name that is not PascalCase or
/// is the wrapper's own.
pub fn wrapped_component_name(component: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let code = strip_comments_for_regex(&declaration_text(component, ctx), CommentLang::TypeScript);
    let init = initializer_at(&code, component.name.len())?;
    let expression = js_trim(&code[init..statement_end(&code, init, false)]);
    let name = match STYLED.as_ref().ok()?.captures(expression) {
        Some(styled) => styled[1].to_string(),
        None if MEMO.as_ref().ok()?.is_match(expression) => wrapped_name(expression)?,
        None => return None,
    };
    (is_pascal_case(&name) && name != component.name).then_some(name)
}
