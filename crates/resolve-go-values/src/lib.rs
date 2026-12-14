//! Go values for reference resolution.

mod go_asserted_local_type;
mod go_builtin_call_type;
mod go_called_type;
mod go_chain_head_type;
mod go_declared_value_type;
mod go_expr_type;
mod go_field_type_of;
mod go_func_field_result_type;
mod go_imported_chain_head_type;
mod go_local_value_of;
mod go_method_on_element;
mod go_method_result_type;
mod go_package_value_type_of;
mod go_package_var_spec_type;
mod go_package_var_type_text;
mod go_receiver_chain_type;
mod go_sliced_type;
mod go_type_args_link;
mod go_valued_has_no_project_methods;

pub use go_asserted_local_type::go_asserted_local_type;
pub use go_declared_value_type::go_declared_value_type;
pub use go_local_value_of::go_local_value_of;
pub use go_method_on_element::go_method_on_element;
pub use go_package_value_type_of::GoPackageValueType;
pub use go_package_value_type_of::go_package_value_type_of;
pub use go_receiver_chain_type::go_receiver_chain_type;
pub use go_valued_has_no_project_methods::go_valued_has_no_project_methods;

mod go_receiver_decl;
mod infer_go_local_receiver;
mod go_field_chain_call;
pub use go_receiver_decl::GoReceiverDecl;
pub use infer_go_local_receiver::infer_go_local_receiver;
pub use go_field_chain_call::go_field_chain_call;
