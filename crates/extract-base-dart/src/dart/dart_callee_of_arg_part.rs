//! dartCalleeOfArgPart, fork 4fdda779 languages/dart.ts:430-454.

use super::navigation::dart_selector_member;
use super::navigation::dart_type_arguments_receiver;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use extract_base_syntax::dart_prev_named;

/// The callee name of the call whose argument-part selector is `arg_part`, so a chained receiver (`Foo.create()`
/// in `Foo.create().bar()`) can be rebuilt: `Foo.create`, `BlocProvider.value` through type arguments, a bare
/// `create`, or `Foo` for a constructor.
pub(super) fn dart_callee_of_arg_part(arg_part: Node, source: &WalkSource<'_>) -> Option<String> {
    let prev = dart_prev_named(arg_part)?;
    let text = |n: Node| source.node_text(n).to_string();
    match prev.kind() {
        "identifier" => Some(text(prev)),
        "selector" => {
            let method = text(dart_selector_member(prev)?);
            let accessor_prev = dart_prev_named(prev);
            if let Some(receiver) = accessor_prev.filter(|p| p.kind() == "identifier") {
                return Some(format!("{}.{method}", text(receiver)));
            }
            Some(match dart_type_arguments_receiver(accessor_prev, *source) {
                Some(type_name) => format!("{type_name}.{method}"),
                None => method,
            })
        }
        _ => None,
    }
}
