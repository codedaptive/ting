//! Type parameters are not project symbols (fork `src/resolution/type-parameters.ts`): a name an enclosing declaration
//! declares as a type parameter means that parameter, never a symbol elsewhere that shares it. The index does not
//! record type parameters, so they are read from the declaration heads around a reference.

mod collect_cpp_templates;
mod collect_go_receiver;
mod collect_head_brackets;
mod collect_parameters;
mod declaration_head;
mod declared_parameters;
mod declared_type_parameters;
mod enclosing_declarations;
pub mod gate_type_parameter;
mod is_closer;
mod is_opener;
mod leading_parameter_name;
mod matching_bracket;
mod name_index;
mod split_top_level;
mod trailing_identifier;
mod type_parameter_memo;
mod type_parameter_memo_clear;
mod type_parameters_in_scope;
pub use gate_type_parameter::gate_type_parameter;
pub use type_parameter_memo::TypeParameterMemo;
pub use type_parameters_in_scope::type_parameters_in_scope;
