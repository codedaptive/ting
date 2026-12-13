//! React scopes for reference resolution.

mod bind_pattern;
mod block_value;
mod is_component_kind;
mod is_exported_component_kind;
mod loaded;
mod loader_value;
mod member_of;
mod scopes;
mod scopes_bind;
mod scopes_name_value;
mod scopes_open;
mod value_of;
mod without_default;

pub use is_component_kind::is_component_kind;
pub use is_exported_component_kind::is_exported_component_kind;
pub use loaded::Loaded;
pub use loader_value::loader_value;
pub use scopes::Scopes;
pub use value_of::value_of;
