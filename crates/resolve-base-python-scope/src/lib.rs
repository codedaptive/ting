//! A Python file read at module scope, the fork's way: its lines with comments blanked, which lines start a
//! statement, which lines belong to a scope itself, how a line binds a name, and every binding of a module global.

mod names_python_word;
mod python_assignment;
mod python_assignment_parts;
mod python_binding;
mod python_binds_locally;
mod python_code_bytes;
mod python_global_bindings;
mod python_import_bindings;
mod python_line_bindings;
mod python_main_block_lines;
mod python_member_lines;
mod python_own_lines;
mod python_statement_starts;
pub use names_python_word::names_python_word;
pub use python_assignment::python_assignment;
pub use python_assignment_parts::PythonAssignmentParts;
pub use python_binding::PythonBinding;
pub use python_binds_locally::python_binds_locally;
pub use python_code_bytes::python_code_bytes;
pub use python_global_bindings::python_global_bindings;
pub use python_import_bindings::python_import_bindings;
pub use python_line_bindings::python_line_bindings;
pub use python_main_block_lines::python_main_block_lines;
pub use python_member_lines::python_member_lines;
pub use python_own_lines::python_own_lines;
pub use python_statement_starts::python_statement_starts;
