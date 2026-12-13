//! Dart grammar mappings, fork 4fdda779 languages/dart.ts:520-557, 628-632, 647-650.

use super::DartExtractor;
use ::shared::Language;
use extract_base_context::{LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};

impl LanguageExtractor for DartExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("dart").unwrap_or_else(|| panic!("dart grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Dart
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_signature"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_definition"]
    }
    // A factory parses inside a `method_signature`, a plain named constructor `Foo._()` as a bare
    // `constructor_signature`; the last two are the bodiless constructors (is_dart_bodiless_ctor).
    fn method_types(&self) -> &'static [&'static str] {
        &[
            "method_signature",
            "constructor_signature",
            "constant_constructor_signature",
            "redirecting_factory_constructor_signature",
        ]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_declaration"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["enum_constant"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_alias"]
    }
    // `part 'x.g.dart';` links the library to its part as an import does; `part of` adds nothing and stays out.
    fn import_types(&self) -> &'static [&'static str] {
        &["import_or_export", "part_directive"]
    }
    fn params_field(&self) -> &'static str {
        "formal_parameter_list"
    }
    fn return_field(&self) -> &'static str {
        "type"
    }
    // Annotations stand between a member and its dartdoc, so the docstring walk steps over them; comments stand
    // between annotations and their declaration, so the decorator scan steps over those.
    fn options(&self) -> WalkerOptions {
        WalkerOptions {
            extra_class_types: &["mixin_declaration", "extension_declaration", "extension_type_declaration"],
            docstring_step_over: &["annotation"],
            decorator_step_over: &["comment", "documentation_comment"],
            ..WalkerOptions::default()
        }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
