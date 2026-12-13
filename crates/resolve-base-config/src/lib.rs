//! What a resolver run reads once about the project: its aliases, its workspace packages, its manifests and its C/C++
//! include directories. The fork keeps these on its resolution context; here they live in a `ProjectConfig` the import
//! resolver owns.

mod aliases;
mod cpp_compile_db_files;
mod cpp_include_dirs;
mod is_declared_package;
mod manifest_scope;
mod nearest_aliases;
mod node_builtins;
mod project_config;
mod read_compile_db_include_dirs;
mod read_manifest_scope;
mod relative_to_root;
mod shlex_split;
mod workspace;
pub use cpp_compile_db_files::CPP_COMPILE_DB_FILES;
pub use project_config::ProjectConfig;
pub use read_compile_db_include_dirs::read_compile_db_include_dirs;
