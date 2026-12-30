//! The driver's built-in filter for dotted Python calls: the built-in type and method names, whether a call is
//! dropped as the runtime's, and whether its receiver is instead a project module the file imports.

mod is_python_built_in_dropped_call;
mod is_python_builtin_name;
mod is_python_imported_project_module;
mod python_built_in_methods;
mod python_built_in_types;
pub(crate) use is_python_built_in_dropped_call::is_python_built_in_dropped_call;
pub(crate) use is_python_builtin_name::is_python_builtin_name;
use is_python_imported_project_module::is_python_imported_project_module;
pub(crate) use python_built_in_methods::PYTHON_BUILT_IN_METHODS;
pub(crate) use python_built_in_types::PYTHON_BUILT_IN_TYPES;
#[cfg(test)]
mod is_python_built_in_dropped_call_tests;
#[cfg(test)]
mod is_python_builtin_name_tests;
#[cfg(test)]
mod is_python_imported_project_module_tests;
#[cfg(test)]
mod python_built_in_methods_tests;
#[cfg(test)]
mod python_built_in_types_tests;
