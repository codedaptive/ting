//! How the code around a dotted Python reference binds its receiver: the module the file imports, a local value, or
//! a function-local import (fork `pythonReceiverBinding` and the scans it reads, name-matcher.ts:740-1055).

mod python_import_binds;
mod python_param_names;
mod python_receiver_binding;
mod python_receiver_binding_enum;
mod python_scope_binding;
mod python_statement_binds;
mod python_statement_binds_at;
mod python_top_level_parts;
use python_import_binds::python_import_binds;
use python_param_names::python_param_names;
pub use python_receiver_binding::python_receiver_binding;
pub use python_receiver_binding_enum::PythonReceiverBinding;
use python_scope_binding::python_scope_binding;
use python_statement_binds::python_statement_binds;
use python_statement_binds_at::python_statement_binds_at;
use python_top_level_parts::python_top_level_parts;
