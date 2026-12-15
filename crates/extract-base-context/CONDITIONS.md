# Language and walker contracts

- `LanguageExtractor::grammar` loads in a new parser and accepts the language sample: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::language` matches the requested language: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::function_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::class_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::method_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::interface_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::struct_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::union_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::enum_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::enum_member_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::type_alias_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::field_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::property_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::variable_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::import_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::call_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::instantiation_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::package_types` returns distinct, nonempty syntax names or an empty list: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::name_field` names a nonempty field for mapped declarations: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::body_field` names a nonempty field for mapped declarations: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::params_field` names a nonempty field for mapped declarations: ../extract-base/tests/language.rs::built_in_grammars
- Hook-only declarations omit name, body and parameter fields together: ../extract-nix/tests/language.rs::nix_grammar
- Omitted declaration fields require empty syntax mappings: ../extract-terraform/tests/language.rs::terraform_grammar
- `LanguageExtractor::return_field` names a nonempty grammar field: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::options` declares no empty override names: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::hooks` prepares the sample for the selected parser: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageExtractor::metadata` describes the parsed declaration in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::pre_parse` is repeatable for identical source and path: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::is_ambient_function` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::re_export_as_written` is stable for unchanged source: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::begin_file` respects the current file and scope during extraction: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::visit_node` respects the current file and scope during extraction: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::extract_call` respects the current file and scope during extraction: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::extract_import` respects the current file and scope during extraction: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::extract_package` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::resolve_name` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::recover_mangled_name` preserves a plain identifier: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::resolve_body` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::declaration_wrapper` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::body_docstring` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::property_name` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::classify_class` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::classify_method` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::classify_method_in` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::type_alias_kind` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::receiver_type` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::class_scope` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::misparsed_function` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::synthesize_members` respects the current file and scope during extraction: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::bare_call` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `LanguageHooks::member_read` gives the same result for equivalent syntax in either encoding: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::signature` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::visibility` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::visibility_in` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_static_in` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_async_in` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_const_in` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_abstract_in` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_exported` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_async` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_static` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_abstract` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::is_const` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::return_type` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::modifiers` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::modifiers_in` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::decorators` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars
- `MetadataHooks::type_parameters` reports the same optional metadata in both encodings: ../extract-base/tests/language.rs::built_in_grammars

## Walker services

- `Walker::create_node` — an empty name creates no row: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::create_node` — a named row retains its UTF-16 column: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::position` — astral characters count as two UTF-16 units: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::position` — a newline advances the line and resets the column: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::walk_source` — the root spans the original text: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::push_scope` — the selected declaration becomes the current owner: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::add_ref` — a reference keeps its owner, name and source coordinates: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::pop_scope` — the previous owner is restored: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::walk_initializer` — a call belongs to its enclosing owner: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::visit_function_body` — an explicit second visit records a second call: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::visit_node` — a function declaration creates a function row: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::visit_from_hook` — a selected child reaches declaration dispatch: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::extract_import` — a side-effect import records the module: ../extract-base/tests/language.rs::native_walker_contract
- `Walker::visit_node` — a cancelled walk creates no further nodes: ../extract-base/tests/language.rs::native_walker_contract

Both contracts also run in [the stand-in tests](../extract-probes/tests/language.rs).

## Cancellation

- `ExtractCancel::new, set, is_set` — cancellation is visible across threads and only to clones: tests/cancel.rs::cancellation_is_visible_across_threads_and_only_to_clones
