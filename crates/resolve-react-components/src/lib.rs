//! React components for reference resolution.

mod declared_component;
mod declared_component_type;
mod declared_value;
mod default_exported_name;
mod exported_component;
mod exported_component_in;
mod exported_local;
mod lazy_module_file;
mod lazy_route_component;
mod lazy_value_modules;
mod max_reexport_hops;
mod own_export;
mod picked_export;
mod re_exports_of;

pub use declared_component::declared_component;
pub use declared_component_type::DeclaredComponent;
pub use exported_component::exported_component;
pub use lazy_value_modules::lazy_value_modules;
