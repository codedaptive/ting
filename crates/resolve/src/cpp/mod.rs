//! C and C++ declared types (fork `src/resolution/cpp-supertypes.ts`, `isCppDeclaredTypeRef` and the declared path of
//! `matchCppDeclaredType`/`lookUpCppClass`): the type a member of a C or C++ class or an alias is declared with, found
//! by C++ name lookup from the holder's scope among the declarations its translation unit can see: the name a macro
//! renames it to there first, then the name as written, through the scopes around it with class bases, qualified
//! names, the `using`s and namespace aliases before it, the global scope, and the files that include the holder's.
//! Every such reference is answered here, a type or no edge; none goes on to ordinary routing. The fork steps not
//! ported give no edge where the fork may link: an alias in the middle of a qualified name and the namespace a macro
//! opens.

mod c_macro_header_renames;
mod c_macro_rename_memo;
mod c_macro_rename_memo_clear;
mod c_macro_rename_memo_rename;
mod collect_template_header;
mod cpp_base_clause;
mod cpp_base_memo;
mod cpp_base_memo_bases;
mod cpp_base_memo_clear;
mod cpp_class_named;
mod cpp_declared;
mod cpp_declared_lookup;
mod cpp_declared_memos;
mod cpp_declared_name_refused;
mod cpp_declared_named;
mod cpp_includer_memo;
mod cpp_includer_memo_clear;
mod cpp_includer_memo_includers;
mod cpp_lookup;
mod cpp_macro_memo;
mod cpp_macro_memo_clear;
mod cpp_macro_memo_defined_at;
mod cpp_macro_memo_include;
mod cpp_macro_memo_summary;
mod cpp_namespace_aliases;
mod cpp_namespace_aliases_in;
mod cpp_parent_scope;
mod cpp_scopes_within;
mod cpp_template_memo;
mod cpp_template_memo_clear;
mod cpp_template_memo_parameters;
mod cpp_type_named;
mod cpp_type_segments;
mod cpp_using;
mod cpp_using_kind;
mod cpp_using_lookup;
mod cpp_using_memo;
mod cpp_using_memo_clear;
mod cpp_using_memo_namespace_aliases;
mod cpp_using_memo_usings;
mod cpp_usings_in;
mod declaration_node;
mod declared_in;
mod defined_by_includer;
mod directive_lines;
mod index_c_macro_renames;
mod is_c_header_file;
mod is_cpp_alias_file;
mod is_cpp_class;
mod is_cpp_declared_type_ref;
mod is_cpp_identifier;
mod is_cpp_type;
mod js_space_class;
mod lookup_segments;
mod macro_directive_calls_itself;
mod macro_directive_event;
mod macro_directive_guards_itself;
mod macro_timeline;
mod macro_truth;
mod macro_walk;
mod macro_walk_branch;
mod macro_walk_condition;
mod macro_walk_define;
mod macro_walk_definition;
mod macro_walk_scan;
mod macro_walk_translation_unit;
mod macro_walk_visit;
mod match_cpp_declared_type;
mod member_of;
mod pick;
mod receiver;
mod seen_from;
mod sole_c_tail;
mod split_cpp_arguments;
mod split_cpp_top_level;
mod strip_cpp_template_arguments;
mod template_parameters_around;
mod type_declarations;
pub(crate) use c_macro_rename_memo::CMacroRenameMemo;
pub(crate) use cpp_base_memo::CppBaseMemo;
pub(crate) use cpp_declared_memos::CppDeclaredMemos;
pub(crate) use cpp_includer_memo::CppIncluderMemo;
pub(crate) use cpp_macro_memo::CppMacroMemo;
pub(crate) use cpp_namespace_aliases_in::cpp_namespace_aliases_in;
pub(crate) use cpp_template_memo::CppTemplateMemo;
pub(crate) use cpp_using_memo::CppUsingMemo;
pub(crate) use index_c_macro_renames::index_c_macro_renames;
pub(crate) use is_c_header_file::is_c_header_file;
pub(crate) use is_cpp_alias_file::is_cpp_alias_file;
pub(crate) use is_cpp_declared_type_ref::is_cpp_declared_type_ref;
pub(crate) use match_cpp_declared_type::match_cpp_declared_type;
pub(crate) use receiver::cpp_paren_list_after;
pub(crate) use receiver::match_cpp_receiver_call;
pub(crate) use split_cpp_arguments::split_cpp_arguments;
#[cfg(test)]
mod c_macro_header_renames_tests;
#[cfg(test)]
mod c_macro_rename_memo_tests;
#[cfg(test)]
mod c_macro_rename_memo_clear_tests;
#[cfg(test)]
mod c_macro_rename_memo_rename_tests;
#[cfg(test)]
mod collect_template_header_tests;
#[cfg(test)]
mod cpp_declared_name_refused_tests;
#[cfg(test)]
mod cpp_declared_named_tests;
#[cfg(test)]
mod cpp_includer_memo_includers_tests;
#[cfg(test)]
mod cpp_macro_memo_defined_at_tests;
#[cfg(test)]
mod cpp_parent_scope_tests;
#[cfg(test)]
mod cpp_scopes_within_tests;
#[cfg(test)]
mod cpp_template_memo_tests;
#[cfg(test)]
mod cpp_template_memo_clear_tests;
#[cfg(test)]
mod cpp_template_memo_parameters_tests;
#[cfg(test)]
mod cpp_using_memo_tests;
#[cfg(test)]
mod cpp_using_memo_clear_tests;
#[cfg(test)]
mod declaration_node_tests;
#[cfg(test)]
mod defined_by_includer_tests;
#[cfg(test)]
mod directive_lines_tests;
#[cfg(test)]
mod index_c_macro_renames_tests;
#[cfg(test)]
mod is_c_header_file_tests;
#[cfg(test)]
mod is_cpp_declared_type_ref_tests;
#[cfg(test)]
mod is_cpp_identifier_tests;
#[cfg(test)]
mod is_cpp_type_tests;
#[cfg(test)]
mod match_cpp_declared_type_tests;
#[cfg(test)]
mod pick_tests;
#[cfg(test)]
mod seen_from_tests;
#[cfg(test)]
mod sole_c_tail_tests;
#[cfg(test)]
mod split_cpp_arguments_tests;
#[cfg(test)]
mod split_cpp_top_level_tests;
#[cfg(test)]
mod strip_cpp_template_arguments_tests;
#[cfg(test)]
mod template_parameters_around_tests;
