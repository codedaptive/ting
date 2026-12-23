//! C#'s exact-name candidate filter: which members and types a bare C# name can reach, and which types a name
//! written with type arguments can be (fork `name-matcher.ts:14579`, `14678-14680`), with its memo, kept in
//! `ExactNameMemo`; and the pieces the C# receiver step reads too: a declaration's source past its attributes,
//! whether a bare type name can mean a type, and `remember`, through which it keeps a file's aliases in the memo.

mod csharp_ancestor_names;
mod csharp_declaration_source;
mod csharp_declared_arity;
mod csharp_exact_name_filter;
mod csharp_global_usings;
mod csharp_global_usings_in;
mod csharp_memo;
mod csharp_memo_clear;
mod csharp_namespace_scope;
mod csharp_namespace_scope_of;
mod csharp_parent_dir;
mod csharp_past_attributes;
mod csharp_project_file_usings;
mod csharp_project_files;
mod csharp_project_usings;
mod csharp_static_usings;
mod csharp_supertypes_of;
mod csharp_type_arity_fits;
mod csharp_written_arity;
mod is_csharp_member_in_scope;
mod is_csharp_member_kind;
mod is_csharp_nested_type_in_scope;
mod is_csharp_type_kind;
mod is_csharp_type_visible;
mod is_static_word;
mod remember;
mod split_base_list;
pub(crate) use csharp_declaration_source::csharp_declaration_source;
pub(crate) use csharp_exact_name_filter::csharp_exact_name_filter;
pub(crate) use csharp_global_usings_in::csharp_global_usings_in;
pub(crate) use csharp_memo::CsharpMemo;
pub(crate) use csharp_past_attributes::csharp_past_attributes;
pub(crate) use csharp_type_arity_fits::csharp_type_arity_fits;
pub(crate) use is_csharp_type_visible::is_csharp_type_visible;
pub(crate) use remember::remember;
#[cfg(test)]
mod csharp_ancestor_names_tests;
#[cfg(test)]
mod csharp_declaration_source_tests;
#[cfg(test)]
mod csharp_declared_arity_tests;
#[cfg(test)]
mod csharp_exact_name_filter_tests;
#[cfg(test)]
mod csharp_exact_name_tests;
#[cfg(test)]
mod csharp_global_usings_tests;
#[cfg(test)]
mod csharp_memo_clear_tests;
#[cfg(test)]
mod csharp_namespace_scope_of_tests;
#[cfg(test)]
mod csharp_parent_dir_tests;
#[cfg(test)]
mod csharp_past_attributes_tests;
#[cfg(test)]
mod csharp_project_file_usings_tests;
#[cfg(test)]
mod csharp_project_files_tests;
#[cfg(test)]
mod csharp_project_usings_tests;
#[cfg(test)]
mod csharp_static_usings_tests;
#[cfg(test)]
mod csharp_supertypes_of_tests;
#[cfg(test)]
mod csharp_type_arity_fits_tests;
#[cfg(test)]
mod csharp_written_arity_tests;
#[cfg(test)]
mod is_csharp_member_in_scope_tests;
#[cfg(test)]
mod is_csharp_member_kind_tests;
#[cfg(test)]
mod is_csharp_nested_type_in_scope_tests;
#[cfg(test)]
mod is_csharp_type_kind_tests;
#[cfg(test)]
mod is_csharp_type_visible_tests;
#[cfg(test)]
mod is_static_word_tests;
#[cfg(test)]
mod remember_tests;
#[cfg(test)]
mod split_base_list_tests;
