//! Framework spring for reference resolution.

mod annotated_method_name;
mod canonical_config_key;
mod detect_spring;
mod extract_spring;
mod is_spring_config_file;
mod join_path;
mod parse_mapping_paths;
mod read_annotation;
mod resolve_config_key;
mod resolve_spring;
mod resolve_spring_convention;
mod route_handler_at;
mod skip_group;
mod spring_config_constants;
mod spring_config_nodes;
mod spring_framework;
mod spring_node;
mod spring_route_nodes;
mod spring_value_bindings;

pub use spring_framework::SpringFramework;
