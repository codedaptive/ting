//! Class calls for reference resolution.

mod class_strategy_method;
mod find_own_method;
mod inherited_class_method;
mod is_react_lifecycle_method;
mod is_vue_component_method;
mod js_file_assigns_member;
mod reachable_classes;

pub use class_strategy_method::class_strategy_method;
pub use find_own_method::find_own_method;
pub use inherited_class_method::inherited_class_method;
pub use is_react_lifecycle_method::is_react_lifecycle_method;
pub use is_vue_component_method::is_vue_component_method;
pub use js_file_assigns_member::js_file_assigns_member;
pub use reachable_classes::reachable_classes;

/// Evidence for the common class and method searches at a single call site.
pub struct ClassSearch<'a> {
    /// Is this declaration reachable from the current reference?
    pub visible: &'a dyn Fn(&shared_model::Node) -> bool,
    /// Names of the immediate supertypes in declaration order.
    pub supertypes: &'a dyn Fn(&shared_model::Node) -> Vec<String>,
}
