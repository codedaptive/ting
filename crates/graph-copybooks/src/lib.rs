//! COBOL copybooks a query names: the fork's cobol-copybooks.ts. A copybook member name is how COBOL code is
//! talked about, so a query token naming one asks for the copybook's source and every statement that includes it.

mod copybook_member_tokens;
pub mod find_named_copybooks;
mod is_copybook_include;
mod max_copybook_includes;
mod named_copybook;
pub use copybook_member_tokens::copybook_member_tokens;
pub use find_named_copybooks::find_named_copybooks;
pub use is_copybook_include::is_copybook_include;
pub use max_copybook_includes::MAX_COPYBOOK_INCLUDES;
pub use named_copybook::NamedCopybook;
