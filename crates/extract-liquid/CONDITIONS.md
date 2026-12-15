# extract-liquid

## extract_liquid
- The crate answers the fork s cases as the npm reader does → tests/contracts/shopify_json.rs::the_crate_answers_the_fork_s_cases_as_the_npm_reader_does
- The crate differs on four inputs → tests/contracts/shopify_json.rs::the_crate_differs_on_four_inputs
- A name is never cut short → tests/contracts/template/tags.rs::a_name_is_never_cut_short
- A trimmed capture ends at the end of the full match → tests/contracts/template/tags.rs::a_trimmed_capture_ends_at_the_end_of_the_full_match
- An assign and captures of one name on one line stay apart → tests/contracts/template/tags.rs::an_assign_and_captures_of_one_name_on_one_line_stay_apart
- The tags inside a capture are still read → tests/contracts/template/tags.rs::the_tags_inside_a_capture_are_still_read
- A tag in a liquid block has its real line and both spellings count → tests/contracts/template/tags.rs::a_tag_in_a_liquid_block_has_its_real_line_and_both_spellings_count
- A bare render outside a liquid block is not a tag → tests/contracts/template/tags.rs::a_bare_render_outside_a_liquid_block_is_not_a_tag
- Tag like strings and inline comments are not scanned twice → tests/contracts/template/tags.rs::tag_like_strings_and_inline_comments_are_not_scanned_twice
- Render section and include tags give imports with the tag as signature → tests/contracts/template.rs::render_section_and_include_tags_give_imports_with_the_tag_as_signature
- Tags inside a liquid block are read → tests/contracts/template.rs::tags_inside_a_liquid_block_are_read
- A capture declares a variable in each spelling → tests/contracts/template.rs::a_capture_declares_a_variable_in_each_spelling
- No capture from comments raw regions prose or a nameless tag → tests/contracts/template.rs::no_capture_from_comments_raw_regions_prose_or_a_nameless_tag
- An assign name with a hyphen is read whole → tests/contracts/template.rs::an_assign_name_with_a_hyphen_is_read_whole
- An unclosed silent region suppresses the remaining tags → tests/contracts/template.rs::an_unclosed_silent_region_suppresses_the_remaining_tags
