//! A method call on a call result, for the languages whose resolver splits `<inner>().<method>`
//! (f2b04c92 tree-sitter.ts:6172-6237).

use crate::receivers::{strip_rust_turbofish, swift_unwrapped_text};
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// `Foo::instance().bar()`, `openSession()->run()` (C/C++), `Foo.getInstance().bar()` (Kotlin), `Foo.make().draw()`
/// (Swift), `Foo::new().bar()` (Rust), `New().Method()` (Go): the inner callee is kept so resolution can infer the
/// method's class from what the inner call returns. Only a chain the resolver can type is re-encoded; an instance
/// chain (`list.filter{}.map{}`, `x.foo().bar()`, `obj.Method().Other()`) keeps the bare method name.
pub(crate) fn call_result_name(receiver: Node, method: &str, source: &WalkSource<'_>, language: Language) -> String {
    let (inner, reencode) = match language {
        // Kotlin/Swift expose the inner callee as the call's first named child.
        Language::Kotlin | Language::Swift => {
            let inner: String = receiver.named_child(0).map_or_else(String::new, |callee| {
                let text = match language {
                    Language::Swift => swift_unwrapped_text(callee, *source),
                    _ => source.node_text(callee),
                };
                text.split_whitespace().collect()
            });
            let capitalized = inner.starts_with(|c: char| c.is_ascii_uppercase());
            (inner, capitalized)
        }
        _ => {
            let inner_fn = receiver.child_by_field_name("function").map(|f| match f.kind() {
                // The inner call's turbofish is no part of its name (`Foo::create::<T>().run()`).
                "generic_function" if language == Language::Rust => f.child_by_field_name("function").unwrap_or(f),
                _ => f,
            });
            let written: String = inner_fn.map_or_else(String::new, |f| {
                source.node_text(f).replace("->", ".").split_whitespace().collect()
            });
            let inner = match language {
                Language::Rust => strip_rust_turbofish(&written),
                _ => written,
            };
            let reencode = match language {
                Language::Rust => inner_fn.is_some_and(|f| f.kind() == "scoped_identifier"),
                Language::Go => inner_fn.is_some_and(|f| f.kind() == "identifier"),
                Language::Scala => inner.starts_with(|c: char| c.is_ascii_uppercase()),
                _ => !inner.is_empty(),
            };
            (inner, reencode)
        }
    };
    if reencode {
        format!("{inner}().{method}")
    } else {
        method.to_string()
    }
}
