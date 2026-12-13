//! Dart chain type for reference resolution.

mod dart_call_result;
mod dart_constant_type;
mod dart_expression_value;
mod dart_field_type;
mod dart_initializer_type;
mod dart_link_declared;
mod dart_local_type;
mod dart_non_type_words;
mod dart_owner_of;
mod dart_type_argument_lookups;
mod dart_value;
mod dart_variable_type;
mod match_dart_chain_link;
mod type_dart_chain;
mod type_dart_head;
mod type_dart_link;
mod type_dart_member_use;
mod type_dart_paren;
mod type_dart_prefixed_head;

pub use match_dart_chain_link::match_dart_chain_link;
