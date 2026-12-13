//! Jvm receiver for reference resolution.

mod java_field_chain_type;
mod java_field_signature_type;
mod java_field_type;
mod java_type_ref;
mod jvm_local_receiver_type;
mod jvm_type_decls;
mod jvm_type_name;
mod match_java_static_field_call;
mod match_jvm_receiver_call;
mod names_method_owner;

pub use match_jvm_receiver_call::match_jvm_receiver_call;
mod retarget_self_overload;

mod language;
pub use language::JvmResolver;
mod is_kotlin_extension_in_scope;
mod is_kotlin_number_bitwise;
