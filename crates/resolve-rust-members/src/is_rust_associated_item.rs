//! `is_rust_associated_item`: is a Rust node an `impl`'s or a trait's associated type or const?

use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// Whether `n` is an associated Rust item: a `type` or `const` written in an `impl` or a trait (the fork's
/// `isRustAssociatedItem`). It belongs to the type, not the module, so Rust reaches it only through a path (`Self::Err`,
/// `<T as FromStr>::Err`, `T::Err`), never by its name alone, and no module path or `use` names it. The extractor
/// qualifies it by the impl's type or its trait, as it does the methods; a module's own alias or const is qualified by
/// nothing.
pub fn is_rust_associated_item(n: &Node) -> bool {
    n.language == Language::Rust
        && matches!(n.kind, NodeKind::TypeAlias | NodeKind::Variable | NodeKind::Constant)
        && n.qualified_name.contains("::")
}
