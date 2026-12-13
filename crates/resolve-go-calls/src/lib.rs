//! Go calls for reference resolution.

mod go_type_position_target;
mod match_go_asserted_call;
mod match_go_chained_call;
mod match_go_indexed_call;

pub use go_type_position_target::go_type_position_target;
pub use match_go_asserted_call::match_go_asserted_call;
pub use match_go_chained_call::match_go_chained_call;
pub use match_go_indexed_call::match_go_indexed_call;
mod go_receiver;

mod language;
pub use language::GoResolver;
mod go_member_function_ref;
pub use go_member_function_ref::go_member_function_ref;
mod go_typed_receiver_call;
mod go_field_chain_call;
mod match_go_package_value_call;
mod match_go_stdlib_named_local_call;
mod infer_go_local_receiver;
mod go_receiver_decl;
use go_receiver_decl::GoReceiverDecl;
