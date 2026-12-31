mod comment_forms;
mod comment_forms_of;
mod declaration;
mod declarations;
mod declarations_literals;
mod declarations_tokens;
mod declared_level;
mod syntax;
pub use comment_forms::CommentForms;
pub use declaration::Declaration;
pub use declarations::declarations;
pub use declared_level::declared_level;
pub use syntax::Syntax;
#[cfg(test)]
mod comment_forms_of_tests;
#[cfg(test)]
mod declarations_tests;
#[cfg(test)]
mod declared_level_tests;
