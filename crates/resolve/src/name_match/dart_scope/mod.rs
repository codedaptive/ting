//! Dart's exact-name candidate filter and ranking (fork `name-matcher.ts:14596-14604`, `14688-14689`): a
//! receiver-less bare call reaches only the members and type values of the hierarchy around it, the nearest first; no
//! reference reaches a named constructor by its name alone, nor another library's `_name`; a bare call or a plain
//! type name reaches only the top-level declarations its library sees (`library`), its own library's first. Beside the
//! filter: the chain-link check (`is_dart_chain_link`), the typed chain-link reader that links the member a later link's
//! typed receiver reaches (`match_dart_chain_link`, in `chain_type`), and the parameter-and-local gate
//! (`gate_dart_local`, in `local_scope`) the driver applies, the getter a member read runs (`match_dart_member_read`,
//! in `members`), which the driver asks before the chain link, whether a method is another library's unnamed extension
//! member (`is_foreign_unnamed_dart_extension_member`, in `members`), which a by-name method guess drops, the
//! `extension` a class node stands for (`dart_extension_decl`, in `members`), which the fuzzy matcher reads, and the
//! decision `match_reference` takes before name matching (`decide_dart_reference`): a call through an import prefix,
//! then the project file a directive's URI names.

mod chain_text;
mod chain_type;
mod dart_exact_name_filter;
mod dart_head;
mod dart_head_of;
mod dart_hierarchy_at;
mod dart_import_prefix_of;
mod dart_memo;
mod dart_memo_clear;
mod dart_member_depth;
mod dart_rank;
mod dart_supertypes_of;
mod dart_type_kinds;
mod decide_dart_reference;
mod is_dart_chain_link;
mod is_dart_constructor;
mod is_dart_library_decl;
mod is_dart_member;
mod is_dart_private_of_another_library;
mod is_dart_top_level_visible;
mod is_dart_type_ref;
mod is_dart_type_value;
mod is_plain_dart_call;
mod is_receiver_less_dart_call;
pub(crate) mod library;
mod local_scope;
mod members;
mod nearest_dart_members;
mod prefer_own_dart_library;
pub(crate) use dart_exact_name_filter::dart_exact_name_filter;
pub(crate) use dart_memo::DartMemo;
pub(crate) use dart_rank::dart_rank;
pub(crate) use chain_type::match_dart_chain_link;
pub(crate) use is_dart_chain_link::is_dart_chain_link;
pub(crate) use local_scope::gate_dart_local;
pub(crate) use decide_dart_reference::decide_dart_reference;
pub(crate) use members::dart_extension_decl;
pub(crate) use members::is_foreign_unnamed_dart_extension_member;
pub(crate) use members::match_dart_member_read;
#[cfg(test)]
mod dart_exact_name_filter_tests;
#[cfg(test)]
mod dart_library_exact_name_tests;
#[cfg(test)]
mod dart_head_of_tests;
#[cfg(test)]
mod dart_hierarchy_at_tests;
#[cfg(test)]
mod dart_import_prefix_of_tests;
#[cfg(test)]
mod dart_member_depth_tests;
#[cfg(test)]
mod dart_memo_clear_tests;
#[cfg(test)]
mod dart_rank_tests;
#[cfg(test)]
mod decide_dart_reference_tests;
#[cfg(test)]
mod dart_supertypes_of_tests;
#[cfg(test)]
mod is_dart_chain_link_tests;
#[cfg(test)]
mod is_dart_constructor_tests;
#[cfg(test)]
mod is_dart_library_decl_tests;
#[cfg(test)]
mod is_dart_member_tests;
#[cfg(test)]
mod is_dart_private_of_another_library_tests;
#[cfg(test)]
mod is_dart_top_level_visible_tests;
#[cfg(test)]
mod is_dart_type_ref_tests;
#[cfg(test)]
mod is_dart_type_value_tests;
#[cfg(test)]
mod is_plain_dart_call_tests;
#[cfg(test)]
mod is_receiver_less_dart_call_tests;
#[cfg(test)]
mod nearest_dart_members_tests;
#[cfg(test)]
mod prefer_own_dart_library_tests;
