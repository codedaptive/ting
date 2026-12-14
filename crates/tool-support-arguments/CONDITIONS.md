# tool-support-arguments

- Absent zero and not a number take the fallback → tests/cases/clamped_number.rs::absent_zero_and_not_a_number_take_the_fallback
- A number or numeric string is held to the range → tests/cases/clamped_number.rs::a_number_or_numeric_string_is_held_to_the_range
- Refused formats name bad strings and handler failures give retry guidance → tests/cases/failures.rs::refused_formats_name_bad_strings_and_handler_failures_give_retry_guidance
- Numbers booleans and strings read as javascript reads them → tests/cases/js_number.rs::numbers_booleans_and_strings_read_as_javascript_reads_them
- Radix strings round once to even and infinity must be spelled exactly → tests/cases/js_number.rs::radix_strings_round_once_to_even_and_infinity_must_be_spelled_exactly
- A non empty string is given back untrimmed → tests/cases/required_string.rs::a_non_empty_string_is_given_back_untrimmed
- Absent empty and non strings are refused → tests/cases/required_string.rs::absent_empty_and_non_strings_are_refused
- An overlong string is refused with its length → tests/cases/required_string.rs::an_overlong_string_is_refused_with_its_length
- A required string of exactly 10,000 UTF-16 units is accepted → tests/cases/required_string.rs::utf16_limit_is_inclusive
- A required string of 10,001 units is rejected even with fewer Unicode scalars → tests/cases/required_string.rs::utf16_limit_is_inclusive
- projectPath is a string describing the default index directory and worktree boundary → tests/schema.rs::project_schema
- Tool annotations advertise read-only, idempotent, closed-world calls → tests/schema.rs::project_schema
- Open failures include the retry and recovery instructions on a new line → tests/schema.rs::project_schema
- Refusal names a bad string but omits a non-string format → tests/cases/failures.rs::refused_formats_name_bad_strings_and_handler_failures_give_retry_guidance
- Internal failures include the original message and retry instructions → tests/cases/failures.rs::refused_formats_name_bad_strings_and_handler_failures_give_retry_guidance
