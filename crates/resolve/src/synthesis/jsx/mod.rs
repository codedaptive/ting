//! The jsx-render synthesis pass: each parent to the JSX children it renders and each wrapper component to what it
//! wraps (4fdda779 callback-synthesizer.ts:2033-2796), and the files a JSX file's tags are read through.
//!
//! Past 150 lines only by the `#[cfg(test)]` declarations of its sibling test files (charter rule 5); the bridge
//! itself is under 75.

mod binding_element_at;
mod binds_pattern;
mod byte_at;
mod declared_inside;
mod destructures;
mod enclosing_opener;
mod export_memo;
mod file_tags;
mod file_tags_destructured_at_top;
mod file_tags_new;
mod file_tags_parent_edges;
mod file_tags_scoped_child;
mod file_tags_span_of;
mod functions_around;
mod has_markup;
mod imported_tag_modules;
mod imports_of;
mod is_id_char;
mod is_js_family;
mod is_jsx_child_candidate;
mod is_jsx_child_kind;
mod is_jsx_child_language;
mod is_jsx_family;
mod jsx_candidate_files;
mod jsx_child;
mod jsx_child_edges;
mod jsx_file;
mod jsx_file_export_of;
mod jsx_file_imports;
mod jsx_file_mappings;
mod jsx_file_new;
mod jsx_file_own_value;
mod jsx_tags;
mod key_opens_element;
mod language_for_jsx_file;
mod line_end;
mod line_owners;
mod line_owners_new;
mod line_owners_owns;
mod matching_closer;
mod max_jsx_children;
mod named_child;
mod occurrences;
mod opens_parameters;
mod opens_tag;
mod own_lines_bind;
mod pattern_reach;
mod patterns_bind;
mod pos;
mod project_import;
mod push_rendered;
mod scope_binds;
mod skip_space;
mod span_tags;
mod span_tags_destructured_by;
mod span_tags_new;
mod top_level_patterns;
mod word_ending_at;
mod wrapped_child;
mod wrapper_edges;
mod wraps_component;
mod written_bare;

pub(crate) use has_markup::has_markup;
pub use imported_tag_modules::imported_tag_modules;
pub(crate) use is_js_family::is_js_family;
pub use is_jsx_child_candidate::is_jsx_child_candidate;
pub use jsx_child_edges::jsx_child_edges;
pub(crate) use wraps_component::wraps_component;

#[cfg(test)]
mod binding_element_at_tests;
#[cfg(test)]
mod binds_pattern_tests;
#[cfg(test)]
mod byte_at_tests;
#[cfg(test)]
mod declared_inside_tests;
#[cfg(test)]
mod destructures_tests;
#[cfg(test)]
mod enclosing_opener_tests;
#[cfg(test)]
mod file_tags_destructured_at_top_tests;
#[cfg(test)]
mod file_tags_new_tests;
#[cfg(test)]
mod file_tags_parent_edges_tests;
#[cfg(test)]
mod file_tags_scoped_child_tests;
#[cfg(test)]
mod file_tags_span_of_tests;
#[cfg(test)]
mod functions_around_tests;
#[cfg(test)]
mod has_markup_tests;
#[cfg(test)]
mod imported_tag_modules_tests;
#[cfg(test)]
mod is_id_char_tests;
#[cfg(test)]
mod is_js_family_tests;
#[cfg(test)]
mod is_jsx_child_candidate_tests;
#[cfg(test)]
mod is_jsx_child_kind_tests;
#[cfg(test)]
mod is_jsx_child_language_tests;
#[cfg(test)]
mod is_jsx_family_tests;
#[cfg(test)]
mod jsx_candidate_files_tests;
#[cfg(test)]
mod jsx_child_edges_tests;
#[cfg(test)]
mod jsx_child_tests;
#[cfg(test)]
mod jsx_file_export_of_tests;
#[cfg(test)]
mod jsx_file_imports_tests;
#[cfg(test)]
mod jsx_file_mappings_tests;
#[cfg(test)]
mod jsx_file_new_tests;
#[cfg(test)]
mod jsx_file_own_value_tests;
#[cfg(test)]
mod jsx_tags_tests;
#[cfg(test)]
mod key_opens_element_tests;
#[cfg(test)]
mod language_for_jsx_file_tests;
#[cfg(test)]
mod line_end_tests;
#[cfg(test)]
mod line_owners_new_tests;
#[cfg(test)]
mod line_owners_owns_tests;
#[cfg(test)]
mod matching_closer_tests;
#[cfg(test)]
mod named_child_tests;
#[cfg(test)]
mod occurrences_tests;
#[cfg(test)]
mod opens_parameters_tests;
#[cfg(test)]
mod opens_tag_tests;
#[cfg(test)]
mod own_lines_bind_tests;
#[cfg(test)]
mod patterns_bind_tests;
#[cfg(test)]
mod pos_tests;
#[cfg(test)]
mod project_import_tests;
#[cfg(test)]
mod push_rendered_tests;
#[cfg(test)]
mod scope_binds_tests;
#[cfg(test)]
mod skip_space_tests;
#[cfg(test)]
mod span_tags_destructured_by_tests;
#[cfg(test)]
mod span_tags_new_tests;
#[cfg(test)]
mod top_level_patterns_tests;
#[cfg(test)]
mod word_ending_at_tests;
#[cfg(test)]
mod wrapped_child_tests;
#[cfg(test)]
mod wrapper_edges_tests;
#[cfg(test)]
mod wraps_component_tests;
#[cfg(test)]
mod written_bare_tests;

mod js_importers;
mod jsx_reach;
pub(crate) use js_importers::js_importers;
pub(crate) use jsx_reach::jsx_reach;
#[cfg(test)]
mod jsx_reach_tests;
#[cfg(test)]
mod js_importers_tests;
