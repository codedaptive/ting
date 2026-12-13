//! Method owners for reference resolution.

mod declared_supertypes;
mod is_undeclared_type_name;
mod owner_name;
mod receiver_link;
mod receiver_names_owner;
mod receiver_word_guess;
mod says_test_double;

pub use declared_supertypes::declared_supertypes;
pub use is_undeclared_type_name::is_undeclared_type_name;
pub use owner_name::owner_name;
pub use receiver_link::receiver_link;
pub use receiver_names_owner::receiver_names_owner;
pub use receiver_word_guess::receiver_word_guess;
pub use says_test_double::says_test_double;
