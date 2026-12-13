//! Rust receivers for reference resolution.

mod args_end;
mod is_rust_path_call_reachable;
mod match_rust_as_mut_chain_call;
mod match_rust_call;
mod match_rust_self_call;
mod match_rust_self_field_call;
mod match_rust_self_path;
mod match_rust_typed_receiver_call;
mod match_rust_written_receiver_call;
mod rust_field_chain_at;
mod rust_field_declaration;
mod rust_lent_call;
mod rust_outside_path_type;
mod rust_receiver_text;

pub use match_rust_call::match_rust_call;
pub use is_rust_path_call_reachable::is_rust_path_call_reachable;

mod language;
pub use language::RustResolver;
mod rust_shared_receiver_call;
