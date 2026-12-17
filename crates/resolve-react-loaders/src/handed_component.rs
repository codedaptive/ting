//! `handed_component`: the component of its own file a wrapper call around a declaration hands over (4fdda779
//! frameworks/react.ts:873-886).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

use resolve_react_scopes::is_component_kind;
use resolve_react_bindings::declaration_text;
use resolve_react_bindings::initializer_at;
use resolve_react_bindings::is_pascal_case;
use resolve_react_bindings::statement_end;
use crate::wrapped_name::wrapped_name;

/// `const TableView = observer(TableViewInner)`, or mastodon's `const MemoizedBlurhash = memo(Blurhash)`: the
/// PascalCase component, function or class of `nodes` (the value's file's) the call wraps, by name and qualified
/// name. `None` when the initializer wraps none, or wraps the value's own name.
pub fn handed_component(
    value: &Node,
    ctx: &dyn ResolutionContext,
    nodes: &[Node],
) -> Option<Node> {
    let code = strip_comments_for_regex(&declaration_text(value, ctx), CommentLang::TypeScript);
    let init = initializer_at(&code, value.name.len())?;
    let handed = wrapped_name(&code[init..statement_end(&code, init, false)])?;
    if !is_pascal_case(&handed) || handed == value.name {
        return None;
    }
    nodes
        .iter()
        .find(|n| n.name == handed && n.qualified_name == handed && is_component_kind(n.kind))
        .cloned()
}
