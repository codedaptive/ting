//! Receiver words for reference resolution.

mod flat_word;
mod is_method_owner_kind;
mod is_word;
mod keeps_type_receiver_open;
mod names_external_type;
mod names_owner_type;
mod shares_receiver_word;
mod split_camel_case;
mod split_method_ref;
mod split_ruby_method_ref;

pub use is_method_owner_kind::is_method_owner_kind;
pub use is_word::is_word;
pub use keeps_type_receiver_open::keeps_type_receiver_open;
pub use names_external_type::names_external_type;
pub use shares_receiver_word::shares_receiver_word;
pub use split_camel_case::split_camel_case;
pub use split_method_ref::split_method_ref;
pub use split_ruby_method_ref::split_ruby_method_ref;
