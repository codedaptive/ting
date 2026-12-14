# tool-support-answers

- JSON includes the state keys inside the result object → tests/cases/one_state_json.rs::one_state_json_adds_the_state_keys_before_the_objects_last_brace
- One state JSON with folder puts folder revision right after index state → tests/cases/one_state_json_with_folder.rs::one_state_json_with_folder_puts_folder_revision_right_after_index_state
- One state JSON with folder names the folder on an unsettled read → tests/cases/one_state_json_with_folder.rs::one_state_json_with_folder_names_the_folder_on_an_unsettled_read
- One state text ends an answer with its completeness and index lines → tests/cases/one_state_text.rs::one_state_text_ends_an_answer_with_its_completeness_and_index_lines
- One state text with folder names the folders revision before the index lines → tests/cases/one_state_text_with_folder.rs::one_state_text_with_folder_names_the_folders_revision_before_the_index_lines
- Stale used files trigger one catch-up and a second read, with remaining stale paths reported → tests/cases/read_caught_up.rs::read_caught_up_catch_up_rows_and_stale_fallback
- Stale layer answer is the catch up guidance with the stacks state → tests/cases/stale_layer_answer.rs::stale_layer_answer_is_the_catch_up_guidance_with_the_stacks_state
- Plain index has no catch up guidance → tests/project_handle.rs::plain_index_has_no_catch_up_guidance
- A pending read-only failure preserves the index diagnostic and drains the error slot → tests/project_handle.rs::pending_read_failure_keeps_the_index_diagnostic
- An answer with folder revision information preserves the same read-only diagnostic → tests/project_handle.rs::pending_read_failure_keeps_the_index_diagnostic
