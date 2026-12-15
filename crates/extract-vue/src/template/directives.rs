/// What an attribute is to Vue's template compiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Directive {
    /// `v-for`: aliases, then the source expression.
    For,
    /// A slot-props pattern: `#name`, `v-slot`, `v-slot:name`, Vue 2's `slot-scope` and `scope`.
    Slot,
    /// An event handler: `@x`, `v-on`, `v-on:x`.
    On,
    /// An expression: `:x` and `.x` (`v-bind` and its `.prop` shorthand), `v-bind`, `v-if`, `v-model`, custom `v-*`.
    Expr,
}

/// What the attribute `name` is to Vue, in the fork's order of checks; None for plain HTML.
pub(crate) fn directive_kind(name: &str) -> Option<Directive> {
    if name == "v-for" {
        return Some(Directive::For);
    }
    let slot = name == "v-slot" || name.starts_with("v-slot:") || name == "slot-scope" || name == "scope";
    if name.starts_with('#') || slot {
        return Some(Directive::Slot);
    }
    if name.starts_with('@') || name == "v-on" || name.starts_with("v-on:") {
        return Some(Directive::On);
    }
    if name.starts_with(':') || name.starts_with('.') || name.starts_with("v-") {
        return Some(Directive::Expr);
    }
    None
}
