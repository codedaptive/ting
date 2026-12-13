//! Framework vue router for reference resolution.

mod component_of;
mod extract_vue_routes;
mod field_string;
mod file_by_suffix;
mod parse_vue_routes;
mod route_component;
mod route_walk;
mod route_walk_visit;
mod route_walk_visit_children;
mod vue_component_named;
mod vue_file_language;
mod vue_layout;
mod vue_route_entry;
mod vue_route_id;
mod vue_route_nodes;
mod vue_route_table;
mod vue_route_table_of;

pub use extract_vue_routes::extract_vue_routes;
pub use route_component::route_component;
pub use vue_route_nodes::vue_route_nodes;
pub use vue_route_table::VueRouteTable;
pub use vue_route_table_of::vue_route_table_of;
