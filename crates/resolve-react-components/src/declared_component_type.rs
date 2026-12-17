//! `DeclaredComponent`: what `declared_component` answers (4fdda779 frameworks/react.ts:685-689). Named
//! `declared_component_type.rs` because `declared_component.rs` holds the function of the same name.

use ::shared_model::Node;

/// A value a file declares under a component's name, and what it renders.
#[derive(Clone, Debug, PartialEq)]
pub struct DeclaredComponent {
    /// The module-level `const`, `let` or `var` binding.
    pub declaration: Node,
    /// The component of the module a lazy declaration loads, or the function the value wraps; `None` when there is
    /// none to find, the declaration then being the binding.
    pub component: Option<Node>,
}
