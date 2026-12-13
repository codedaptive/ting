//! Python attributes for reference resolution.

mod match_python_attr_call;
mod match_python_factory_chain;
mod python_annotation_evidence;
mod python_attr_assignment;
mod python_attr_call_on;
mod python_attr_class;
mod python_attr_statement_evidence;
mod python_attr_statements;
mod python_evidence;
mod python_evidence_class;
mod python_factory_returns;
mod python_factory_type;
mod python_has_outside_base;
mod python_runtime_types;
mod python_value_callees;
mod python_value_evidence;

pub use match_python_attr_call::match_python_attr_call;
pub use match_python_factory_chain::match_python_factory_chain;
mod python_receiver_call;

mod language;
pub use language::PythonResolver;
