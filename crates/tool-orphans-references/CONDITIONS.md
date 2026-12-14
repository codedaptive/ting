# tool-orphans-references

- Only code in the selected lines contributes places → tests/cases/code_name_spans.rs::only_code_in_the_selected_lines_contributes_places
- Name spans respect identifiers offsets and utf16 → tests/cases/name_span.rs::name_spans_respect_identifiers_offsets_and_utf16
- An import renaming a symbol is a place but calls through the alias are not → tests/cases/query.rs::an_import_renaming_a_symbol_is_a_place_but_calls_through_the_alias_are_not
- References definition exposes the registered argument schema → tests/cases/references_definition.rs::zut_references_definition
- Test names match whole words only → tests/cases/word_in_name.rs::test_names_match_whole_words_only
- answer_references names the missing symbol argument without claiming an index read → tests/project_handle.rs::missing_symbol_has_no_index_footer
- Missing symbol has no places → tests/cases/query.rs::missing_symbol_has_no_places
- Empty, null and non-string symbols fail before format validation → tests/project_handle.rs::references_refuses_invalid_inputs_before_reading_the_index
- A string other than json produces guidance with its value → tests/project_handle.rs::references_refuses_invalid_inputs_before_reading_the_index
- A non-string format produces generic JSON guidance → tests/project_handle.rs::references_refuses_invalid_inputs_before_reading_the_index
