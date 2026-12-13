//! Enclosing scope for reference resolution.

mod call_receiver_kind;
mod callable_first;
mod declares_supertype;
mod direct_supertypes;
mod header_of;
mod is_member_owner_kind;
mod match_enclosing_scope_member;
mod receiver_kind;
mod scope_search;
mod scope_search_in_scope;
mod scope_search_inherited_by_name;
mod scope_search_inherited_through;
mod scope_search_new;
mod word_positions;

pub use match_enclosing_scope_member::match_enclosing_scope_member;
