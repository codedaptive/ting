//! A Python file read at module scope, the fork's way, for the resolvers: its strings blanked, its statements' text,
//! the writes to a module global, the classes a module global can hold and the method a call through it reaches,
//! and whether a receiver names a module from outside the project. The scans these build on (lines, statement starts,
//! a scope's own lines, how a line binds a name) are `resolve_base::python::module_scope`.

mod blank_python_strings;
mod external_writes;
mod global_target;
mod is_python_module_global;
mod is_python_outside_module_name;
mod is_python_outside_module_receiver;
mod is_python_project_module;
mod is_python_project_module_any_root;
mod module_aliases;
mod python_constructor_call;
mod python_derives_from;
mod python_dynamic_global_write;
mod python_external_writes;
mod python_global_classes;
mod python_global_members;
mod python_global_receiver_target;
mod python_global_write;
mod python_import_keys;
mod python_module_aliases;
mod python_module_files;
mod python_own_global_writes;
mod declared_python_receivers;
mod path_glob_matches;
mod python_declared_receiver_call;
mod python_statement_text;
pub(crate) use blank_python_strings::blank_python_strings;
pub(crate) use external_writes::ExternalWrites;
pub(crate) use global_target::GlobalTarget;
pub(crate) use is_python_module_global::is_python_module_global;
pub(crate) use is_python_outside_module_name::is_python_outside_module_name;
pub(crate) use is_python_outside_module_receiver::is_python_outside_module_receiver;
pub(crate) use is_python_project_module::is_python_project_module;
pub(crate) use is_python_project_module_any_root::is_python_project_module_any_root;
pub(crate) use module_aliases::ModuleAliases;
pub(crate) use python_constructor_call::python_constructor_call;
pub(crate) use python_derives_from::python_derives_from;
pub(crate) use python_dynamic_global_write::python_dynamic_global_write;
pub(crate) use python_external_writes::python_external_writes;
pub(crate) use python_global_classes::python_global_classes;
pub(crate) use python_global_members::python_global_members;
pub(crate) use python_global_receiver_target::python_global_receiver_target;
pub(crate) use python_global_write::PythonGlobalWrite;
pub(crate) use python_import_keys::python_import_keys;
pub(crate) use python_module_aliases::python_module_aliases;
pub(crate) use python_module_files::python_module_files;
pub(crate) use python_own_global_writes::python_own_global_writes;
use declared_python_receivers::declared_python_receivers;
use path_glob_matches::path_glob_matches;
pub(crate) use python_declared_receiver_call::python_declared_receiver_call;
pub(crate) use python_statement_text::python_statement_text;
#[cfg(test)]
mod blank_python_strings_tests;
#[cfg(test)]
mod is_python_module_global_tests;
#[cfg(test)]
mod is_python_outside_module_name_tests;
#[cfg(test)]
mod is_python_outside_module_receiver_tests;
#[cfg(test)]
mod is_python_project_module_any_root_tests;
#[cfg(test)]
mod is_python_project_module_tests;
#[cfg(test)]
mod python_constructor_call_tests;
#[cfg(test)]
mod python_derives_from_tests;
#[cfg(test)]
mod python_dynamic_global_write_tests;
#[cfg(test)]
mod python_external_writes_tests;
#[cfg(test)]
mod python_global_classes_tests;
#[cfg(test)]
mod python_global_members_tests;
#[cfg(test)]
mod python_global_receiver_target_tests;
#[cfg(test)]
mod python_import_keys_tests;
#[cfg(test)]
mod python_module_aliases_tests;
#[cfg(test)]
mod python_module_files_tests;
#[cfg(test)]
mod python_own_global_writes_tests;
#[cfg(test)]
mod declared_python_receivers_tests;
#[cfg(test)]
mod path_glob_matches_tests;
#[cfg(test)]
mod python_declared_receiver_call_tests;
#[cfg(test)]
mod python_statement_text_tests;
