//! Dart members for reference resolution.

mod accessor_tails;
mod dart_enclosing_type;
mod dart_extension_decl;
mod dart_function_named;
mod dart_library_pick;
mod dart_lineage;
mod dart_member_of;
mod dart_prefixed_decls;
mod dart_return_type;
mod dart_static_member;
mod dart_universal_rank;
mod is_dart_getter;
mod is_dart_name_hidden;
mod is_dart_static_member;
mod is_foreign_unnamed_dart_extension_member;
mod is_qualified_member;
mod match_dart_member_read;
mod match_dart_prefixed_call;
mod nearest_to_call;

pub use dart_enclosing_type::dart_enclosing_type;
pub use dart_extension_decl::dart_extension_decl;
pub use dart_function_named::dart_function_named;
pub use dart_library_pick::dart_library_pick;
pub use dart_lineage::dart_lineage;
pub use dart_member_of::dart_member_of;
pub use dart_prefixed_decls::dart_prefixed_decls;
pub use dart_return_type::dart_return_type;
pub use dart_static_member::dart_static_member;
pub use is_dart_getter::is_dart_getter;
pub use is_dart_name_hidden::is_dart_name_hidden;
pub use is_dart_getter::is_dart_setter;
pub use is_foreign_unnamed_dart_extension_member::is_foreign_unnamed_dart_extension_member;
pub use match_dart_member_read::match_dart_member_read;
pub use match_dart_prefixed_call::match_dart_prefixed_call;
mod decide_dart_reference;

mod language;
pub use language::DartResolver;
