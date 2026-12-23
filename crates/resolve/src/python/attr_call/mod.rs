//! A Python call through one attribute of a class (`self.h.execute()`), resolved by the type the attribute holds;
//! a call on what a factory or constructor returns (`X().m`), resolved by the class it makes; and that type, read
//! from the project's text the fork's way: what the class body (or a base's) assigns or annotates, what a factory it
//! calls returns, and the project class a type name means in a file.

pub(crate) mod text;

mod match_python_attr_call;
mod match_python_factory_chain;
mod python_agree;
mod python_annotated_return;
mod python_annotation_evidence;
mod python_attr_answer;
mod python_attr_assignment;
mod python_attr_call_on;
mod python_attr_class;
mod python_attr_statement_evidence;
mod python_attr_statements;
mod python_class_base_names;
mod python_class_bases;
mod python_class_method_names;
mod python_class_named;
mod python_def_kind;
mod python_def_node;
mod python_evidence;
mod python_evidence_class;
mod python_factory_returns;
mod python_factory_type;
mod python_find_method;
mod python_has_outside_base;
mod python_hierarchy_known;
mod python_is_self_annotation;
mod python_lines;
mod python_method_on_class;
mod python_method_scope;
mod python_method_signature;
mod python_module_class;
mod python_return_annotation;
mod python_runtime_types;
mod python_scope_line;
mod python_subclass_method;
mod python_type_answer;
mod python_unique;
mod python_value_callees;
mod python_value_evidence;
pub(crate) use match_python_attr_call::match_python_attr_call;
pub(crate) use match_python_factory_chain::match_python_factory_chain;
pub(crate) use python_agree::python_agree;
pub(crate) use python_annotated_return::python_annotated_return;
pub(crate) use python_annotation_evidence::python_annotation_evidence;
pub(crate) use python_attr_answer::PythonAttrAnswer;
pub(crate) use python_attr_assignment::python_attr_assignment;
pub(crate) use python_attr_call_on::python_attr_call_on;
pub(crate) use python_attr_class::python_attr_class;
pub(crate) use python_attr_statement_evidence::python_attr_statement_evidence;
pub(crate) use python_attr_statements::python_attr_statements;
pub(crate) use python_class_base_names::python_class_base_names;
pub(crate) use python_class_bases::python_class_bases;
pub(crate) use python_class_method_names::python_class_method_names;
pub(crate) use python_class_named::python_class_named;
pub(crate) use python_def_kind::PythonDefKind;
pub(crate) use python_def_node::python_def_node;
pub(crate) use python_evidence::PythonEvidence;
pub(crate) use python_evidence_class::python_evidence_class;
pub(crate) use python_factory_returns::python_factory_returns;
pub(crate) use python_factory_type::python_factory_type;
pub(crate) use python_find_method::{python_find_method, MAX_CLASSES};
pub(crate) use python_has_outside_base::python_has_outside_base;
pub(crate) use python_hierarchy_known::python_hierarchy_known;
pub(crate) use python_is_self_annotation::python_is_self_annotation;
pub(crate) use python_lines::python_lines;
pub(crate) use python_method_on_class::python_method_on_class;
pub(crate) use python_method_scope::PythonMethodScope;
pub(crate) use python_method_signature::python_method_signature;
pub(crate) use python_module_class::python_module_class;
pub(crate) use python_return_annotation::python_return_annotation;
pub(crate) use python_runtime_types::PYTHON_RUNTIME_TYPES;
pub(crate) use python_scope_line::python_scope_line;
pub(crate) use python_subclass_method::python_subclass_method;
pub(crate) use python_type_answer::PythonTypeAnswer;
pub(crate) use python_unique::python_unique;
pub(crate) use python_value_callees::python_value_callees;
pub(crate) use python_value_evidence::python_value_evidence;
#[cfg(test)]
mod python_return_annotation_tests;
#[cfg(test)]
mod python_runtime_types_tests;
#[cfg(test)]
mod python_is_self_annotation_tests;
#[cfg(test)]
mod python_lines_tests;
#[cfg(test)]
mod python_annotated_return_tests;
#[cfg(test)]
mod python_annotation_evidence_tests;
#[cfg(test)]
mod python_value_evidence_tests;
#[cfg(test)]
mod python_value_callees_tests;
#[cfg(test)]
mod python_attr_statements_tests;
#[cfg(test)]
mod python_module_class_tests;
#[cfg(test)]
mod python_class_method_names_tests;
#[cfg(test)]
mod python_class_named_tests;
#[cfg(test)]
mod python_class_base_names_tests;
#[cfg(test)]
mod python_class_bases_tests;
#[cfg(test)]
mod python_find_method_tests;
#[cfg(test)]
mod python_agree_tests;
#[cfg(test)]
mod python_evidence_class_tests;
#[cfg(test)]
mod python_factory_type_tests;
#[cfg(test)]
mod python_attr_class_tests;
#[cfg(test)]
mod python_has_outside_base_tests;
#[cfg(test)]
mod match_python_attr_call_tests;
#[cfg(test)]
mod match_python_factory_chain_tests;
#[cfg(test)]
mod python_attr_call_on_tests;
#[cfg(test)]
mod python_method_on_class_tests;
#[cfg(test)]
mod python_subclass_method_tests;
#[cfg(test)]
mod python_hierarchy_known_tests;
