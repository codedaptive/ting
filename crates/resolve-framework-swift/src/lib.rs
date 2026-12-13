//! Framework swift for reference resolution.

mod closing_brace;
mod closure_call_names;
mod enclosing_type;
mod extract_vapor;
mod named_handler;
mod one_owners_method;
mod resolve_swiftui;
mod resolve_uikit;
mod resolve_vapor;
mod resolve_vapor_handler;
mod swiftui_framework;
mod uikit_framework;
mod vapor_closure_routes;
mod vapor_framework;
mod vapor_group_prefixes;
mod vapor_on_routes;
mod vapor_receiver_types;
mod vapor_route_arguments;
mod vapor_use_routes;

pub use swiftui_framework::SwiftuiFramework;
pub use uikit_framework::UikitFramework;
pub use vapor_framework::VaporFramework;
