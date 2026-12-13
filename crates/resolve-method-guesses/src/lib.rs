//! Method guesses for reference resolution.

mod capitalized_receiver_strategy;
mod class_receiver_strategy;
mod is_foreign_receiver_self_loop;
mod is_imported_module_receiver;
mod is_kotlin_extension_in_scope;
mod is_kotlin_number_bitwise;
mod is_sender_receiver;
mod is_unnamed_test_double;
mod match_method_call;
mod method_name_candidates;
mod method_name_strategy;
mod objc_lone_guess_allowed;
mod php_lone_guess_allowed;
mod receiver_name_guesses;
mod untyped_lone_guess_allowed;

pub use capitalized_receiver_strategy::capitalized_receiver_strategy;
pub use class_receiver_strategy::class_receiver_strategy;
pub use match_method_call::match_method_call;
pub use method_name_strategy::method_name_strategy;
pub use receiver_name_guesses::receiver_name_guesses;
