//! Dispatch declarations and visit their children in scope.

#[macro_use]
extern crate kernel;

mod dispatch_declaration;
mod dispatch_type_declaration;
mod dispatch_variable;
mod extract_swift_member_property;
mod is_cpp_constructor_declaration;
mod visit_in_cpp_brace_scope;
mod visit_namespace;
mod visit_node;
pub(crate) use dispatch_declaration::dispatch_declaration;
pub(crate) use dispatch_type_declaration::dispatch_type_declaration;
pub(crate) use dispatch_variable::dispatch_variable;
pub(crate) use extract_swift_member_property::extract_swift_member_property;
pub(crate) use is_cpp_constructor_declaration::is_cpp_constructor_declaration;
pub(crate) use visit_in_cpp_brace_scope::visit_in_cpp_brace_scope;
pub(crate) use visit_namespace::visit_namespace;
pub use visit_node::visit_node;
