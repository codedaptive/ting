//! Rust's module tree, walked as Rust does (fork `name-matcher.ts`'s module walk): the module a file or an offset is,
//! a file's module path and declaring file, a crate's root, what `crate::`, `self::`, `super::` and a crate's name start from, the items a module declares, the
//! ones its `use`s and globs pass on, the `use`s that bind a name where a reference is, and who can name a private
//! item.

mod is_rust_item_visible_from;
mod is_rust_module_item_kind;
mod is_rust_target_root;
mod rust_attributes_before;
mod rust_crate_root_module;
mod rust_declared_items;
mod rust_declaring_parent;
mod rust_enum_variants;
mod rust_file_module;
mod rust_file_under;
mod rust_files_in;
mod rust_glob_covers;
mod rust_glob_items;
mod rust_glob_scope;
mod rust_globbed_items;
mod rust_join;
mod rust_lib_module;
mod rust_module;
mod rust_module_at;
mod rust_module_dir;
mod rust_module_items;
mod rust_module_path;
mod rust_module_name;
mod rust_module_within;
mod rust_nearest_root_module;
mod rust_node_offset;
mod rust_parent_dir;
mod rust_path_claim;
mod rust_path_decl;
mod rust_path_decls_in;
mod rust_path_loaders;
mod rust_path_loads;
mod rust_paths_items;
mod rust_placed_by_name;
mod rust_ref_offset;
mod rust_submodule;
mod rust_super_module;
mod rust_use_items;
mod rust_use_items_at;
mod rust_use_path_items;
mod rust_visible_use;
mod rust_visible_use_at;
mod rust_walk_modules;
mod walked;
pub(crate) use is_rust_item_visible_from::is_rust_item_visible_from;
pub(crate) use is_rust_module_item_kind::is_rust_module_item_kind;
pub(crate) use rust_crate_root_module::rust_crate_root_module;
pub(crate) use rust_enum_variants::rust_enum_variants;
pub(crate) use rust_file_under::rust_file_under;
pub(crate) use rust_files_in::rust_files_in;
pub(crate) use rust_glob_covers::rust_glob_covers;
pub(crate) use rust_glob_scope::rust_glob_scope;
pub(crate) use rust_module_at::rust_module_at;
pub(crate) use rust_module_dir::rust_module_dir;
pub(crate) use rust_module_name::rust_module_name;
pub(crate) use rust_module_path::rust_module_path;
pub(crate) use rust_node_offset::rust_node_offset;
pub(crate) use rust_path_decl::RustPathDecl;
pub(crate) use rust_path_decls_in::rust_path_decls_in;
pub(crate) use rust_ref_offset::rust_ref_offset;
pub(crate) use rust_submodule::rust_submodule;
pub(crate) use rust_use_items_at::rust_use_items_at;
pub(crate) use rust_use_path_items::rust_use_path_items;
pub(crate) use rust_visible_use::RustVisibleUse;
pub(crate) use rust_visible_use_at::rust_visible_use_at;
#[cfg(test)]
mod is_rust_item_visible_from_tests;
#[cfg(test)]
mod is_rust_module_item_kind_tests;
#[cfg(test)]
mod is_rust_target_root_tests;
#[cfg(test)]
mod rust_crate_root_module_tests;
#[cfg(test)]
mod rust_declared_items_tests;
#[cfg(test)]
mod rust_declaring_parent_tests;
#[cfg(test)]
mod rust_enum_variants_tests;
#[cfg(test)]
mod rust_file_module_tests;
#[cfg(test)]
mod rust_file_under_tests;
#[cfg(test)]
mod rust_glob_covers_tests;
#[cfg(test)]
mod rust_glob_items_tests;
#[cfg(test)]
mod rust_glob_scope_tests;
#[cfg(test)]
mod rust_globbed_items_tests;
#[cfg(test)]
mod rust_join_tests;
#[cfg(test)]
mod rust_lib_module_tests;
#[cfg(test)]
mod rust_module_at_tests;
#[cfg(test)]
mod rust_module_dir_tests;
#[cfg(test)]
mod rust_module_items_tests;
#[cfg(test)]
mod rust_module_path_tests;
#[cfg(test)]
mod rust_module_name_tests;
#[cfg(test)]
mod rust_module_within_tests;
#[cfg(test)]
mod rust_nearest_root_module_tests;
#[cfg(test)]
mod rust_node_offset_tests;
#[cfg(test)]
mod rust_parent_dir_tests;
#[cfg(test)]
mod rust_path_decl_tests;
#[cfg(test)]
mod rust_path_decls_in_tests;
#[cfg(test)]
mod rust_attributes_before_tests;
#[cfg(test)]
mod rust_files_in_tests;
#[cfg(test)]
mod rust_placed_by_name_tests;
#[cfg(test)]
mod rust_path_loads_tests;
#[cfg(test)]
mod rust_path_loaders_tests;
#[cfg(test)]
mod rust_path_claim_tests;
#[cfg(test)]
mod rust_paths_items_tests;
#[cfg(test)]
mod rust_ref_offset_tests;
#[cfg(test)]
mod rust_submodule_tests;
#[cfg(test)]
mod rust_super_module_tests;
#[cfg(test)]
mod rust_use_items_at_tests;
#[cfg(test)]
mod rust_use_items_tests;
#[cfg(test)]
mod rust_use_path_items_tests;
#[cfg(test)]
mod rust_visible_use_at_tests;
#[cfg(test)]
mod rust_walk_modules_tests;
