//! `dispatch_reachable`: whether dynamic dispatch can reach a symbol, so an answer over it may be missing edges.

use ::shared_model::{Language, NodeKind, Visibility};

/// Whether dynamic dispatch can reach this symbol, which gives an answer the `dynamic` reason (SPEC-codegraph-server
/// rule 46). Only a method counts; a free function never does. A method counts when:
/// - its language is dynamically typed (JavaScript, JSX, Python, Ruby, PHP, Lua, Luau);
/// - its language is Go: an interface is satisfied implicitly, so any method with a receiver may be called through one;
/// - its language is Rust and it is not Public: the extractor records a method with any `pub` form (`pub(crate)`
///   and the other `pub(...)` forms too) Public and every other one Private, and a method in `impl Trait for X`
///   carries no `pub`, so a Private method may be a trait member; only a Public method counts as inherent;
/// - in any other language, it is not static and not private: a subclass can override it, and the index records no
///   final, sealed or virtual;
/// - whatever the above say, a node holding it by a `contains` edge is an interface, trait or protocol.
///
/// Where the index cannot tell (no visibility, no static flag), the method counts: "may be missing" is the safe side.
/// `owner_kinds` gives the kinds of the nodes holding it and is called only when the rules before it say false.
pub fn dispatch_reachable(
    kind: NodeKind,
    language: Language,
    visibility: Option<Visibility>,
    is_static: Option<bool>,
    owner_kinds: impl FnOnce() -> Vec<NodeKind>,
) -> bool {
    if kind != NodeKind::Method {
        return false;
    }
    let overridable = match language {
        Language::Javascript
        | Language::Jsx
        | Language::Python
        | Language::Ruby
        | Language::Php
        | Language::Lua
        | Language::Luau
        | Language::Go => true,
        Language::Rust => visibility != Some(Visibility::Public),
        _ => is_static != Some(true) && visibility != Some(Visibility::Private),
    };
    overridable
        || owner_kinds()
            .into_iter()
            .any(|owner| matches!(owner, NodeKind::Interface | NodeKind::Trait | NodeKind::Protocol))
}
