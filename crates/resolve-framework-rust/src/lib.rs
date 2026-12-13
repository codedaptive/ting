//! Framework rust for reference resolution.

mod extract_rust;
mod pick_rust_name;
mod push_rust_route;
mod resolve_rust;
mod resolve_rust_module;
mod rust_actix_routes;
mod rust_attribute_routes;
mod rust_axum_routes;
mod rust_framework;

pub use rust_framework::RustFramework;
