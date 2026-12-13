//! Cpp receiver for reference resolution.

mod cpp_class_written;
mod cpp_data_member;
mod cpp_enclosing_classes;
mod cpp_implicit_receiver;
mod cpp_implicit_this_method;
mod cpp_lacks_method;
mod cpp_member_operator;
mod cpp_member_owner;
mod cpp_method_of;
mod cpp_receiver_decl;
mod cpp_receiver_declaration;
mod cpp_return_class;
mod cpp_typed_receiver_method;
mod is_cpp_library_type;
mod match_cpp_call_chain;
mod match_cpp_constructor;
mod match_cpp_receiver_call;

pub use match_cpp_receiver_call::match_cpp_receiver_call;
mod language;
pub use language::CppResolver;
