//! Which files' top-level declarations a Dart file can name (fork `dart-libraries.ts` at 4fdda779, the parts
//! `isDartTopLevelVisible`, `isDartPrivateOfAnotherLibrary` and `preferOwnDartLibrary` call, and `dartDirectiveFile`).
//!
//! A Dart library is a file and its `part`s. Its top-level scope holds its own declarations, private `_` names
//! included, and every name a library it imports without a prefix exports: that library's own public declarations
//! and, through its `export`s, other libraries'. `show` / `hide` narrow every import and export; a conditional
//! import brings in every alternative; `dart:` libraries and packages outside the project export nothing of it.
//! `package:<name>/<path>` is `<root>/lib/<path>` of the package whose pubspec.yaml says `name: <name>`. Directives
//! are read from each file's head, through the resolver's file memo. Where the library cannot be established (a
//! `part of` naming nothing found, an unreadable file, a file in no package) every file counts as visible to the
//! top-level rules, so they only narrow where the library is known; another file's `_name` is then not visible
//! (`dart_private_visible`). Paths are project-relative.

mod add_directive;
mod add_filter;
mod dart_directive_file;
mod dart_directives;
mod dart_import_prefixes;
mod dart_libraries;
mod dart_library_sees;
mod dart_namespace_directive;
mod dart_part_of;
mod dart_prefix_sees;
mod dart_private_visible;
mod directive_token;
mod directives_of;
mod exports_of;
mod file_scope;
mod identifier_at;
mod imported_filters;
mod in_same_dart_library;
mod library_cx;
mod library_cx_with;
mod library_files_named;
mod library_of;
mod members_of;
mod name_filter;
mod name_filter_lets;
mod name_filter_new;
mod name_filter_then;
mod namespace;
mod package_of_dir;
mod packages_named;
mod parent_dir;
mod part_parent;
mod path_dependencies;
mod pub_package;
mod read_dart_directives;
mod read_dart_string;
mod read_directive_tokens;
mod resolve_dart_uri;
mod scope_of;
mod skip_annotation;
mod skip_group;
mod skip_trivia;
mod yaml_path_dependencies;
pub(super) use dart_directive_file::dart_directive_file;
pub(super) use dart_import_prefixes::dart_import_prefixes;
pub(crate) use dart_directives::DartDirectives;
pub(crate) use dart_libraries::DartLibraries;
pub(crate) use exports_of::exports_of;
pub(crate) use library_cx::LibraryCx;
pub(crate) use library_of::library_of;
pub(crate) use members_of::members_of;
pub(crate) use read_dart_directives::read_dart_directives;
pub(crate) use resolve_dart_uri::resolve_dart_uri;
pub(crate) use dart_library_sees::dart_library_sees;
pub(crate) use dart_prefix_sees::dart_prefix_sees;
pub(crate) use dart_private_visible::dart_private_visible;
pub(crate) use in_same_dart_library::in_same_dart_library;
#[cfg(test)]
mod library_test_support;
#[cfg(test)]
mod add_directive_tests;
#[cfg(test)]
mod add_filter_tests;
#[cfg(test)]
mod dart_directive_file_tests;
#[cfg(test)]
mod dart_library_sees_tests;
#[cfg(test)]
mod dart_prefix_sees_tests;
#[cfg(test)]
mod dart_private_visible_tests;
#[cfg(test)]
mod directives_of_tests;
#[cfg(test)]
mod exports_of_tests;
#[cfg(test)]
mod identifier_at_tests;
#[cfg(test)]
mod imported_filters_tests;
#[cfg(test)]
mod in_same_dart_library_tests;
#[cfg(test)]
mod library_cx_with_tests;
#[cfg(test)]
mod library_files_named_tests;
#[cfg(test)]
mod library_of_tests;
#[cfg(test)]
mod members_of_tests;
#[cfg(test)]
mod name_filter_lets_tests;
#[cfg(test)]
mod name_filter_new_tests;
#[cfg(test)]
mod name_filter_then_tests;
#[cfg(test)]
mod package_of_dir_tests;
#[cfg(test)]
mod packages_named_tests;
#[cfg(test)]
mod parent_dir_tests;
#[cfg(test)]
mod part_parent_tests;
#[cfg(test)]
mod path_dependencies_tests;
#[cfg(test)]
mod read_dart_directives_tests;
#[cfg(test)]
mod read_dart_string_tests;
#[cfg(test)]
mod read_directive_tokens_tests;
#[cfg(test)]
mod resolve_dart_uri_tests;
#[cfg(test)]
mod scope_of_tests;
#[cfg(test)]
mod skip_annotation_tests;
#[cfg(test)]
mod skip_group_tests;
#[cfg(test)]
mod skip_trivia_tests;
#[cfg(test)]
mod yaml_path_dependencies_tests;
#[cfg(test)]
mod dart_import_prefixes_tests;
