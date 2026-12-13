//! Ts fields for reference resolution.

mod match_ts_this_field_call;
mod ts_declared_method;
mod ts_field_call;
mod ts_field_through_bases;
mod ts_known_type_call;
mod ts_method_up_chain;
mod ts_named;
mod ts_named_type;
mod ts_own_method;
mod ts_this_field_parts;
mod ts_type_declared_in;

pub use match_ts_this_field_call::match_ts_this_field_call;
pub use ts_this_field_parts::ts_this_field_parts;
