//! Framework package deps for reference resolution.

mod declared_dependencies;
mod deep_script_directories;
mod depends_on;
mod max_manifests;

pub use depends_on::depends_on;
