# tool-orphans-run

- A failed currency read returns the original error before search → tests/cases/failure.rs::a_failed_currency_read_returns_the_original_error_before_search
- Run orphans calls factory once with trimmed merge base → tests/cases/run_orphans.rs::run_orphans_calls_factory_once_with_trimmed_merge_base
- Run orphans does not call factory on guidance failures → tests/cases/run_orphans.rs::run_orphans_does_not_call_factory_on_guidance_failures
- Unreadable diff is guidance → tests/cases/run_orphans.rs::unreadable_diff_is_guidance
- Unread ranges in modified and renamed files are refused → tests/cases/run_orphans.rs::unread_ranges_in_modified_and_renamed_files_are_refused
- Search error becomes guidance → tests/cases/run_orphans.rs::search_error_becomes_guidance
- Incomplete search becomes guidance → tests/cases/run_orphans.rs::incomplete_search_becomes_guidance
- A missing base is refused before an invalid format → tests/cases/run_orphans.rs::guidance_precedence
- A bad format is refused before checking the ref → tests/cases/run_orphans.rs::guidance_precedence
- An unknown ref includes the shallow checkout remedy → tests/cases/run_orphans.rs::guidance_precedence
- A missing merge base names the root → tests/cases/run_orphans.rs::guidance_precedence
- No format and explicit text both select text → tests/cases/run_orphans.rs::output_format_is_selected
- JSON selects a structured report and unheld paths count by class → tests/cases/run_orphans.rs::output_format_is_selected
- An absent or empty CLI base gives the same guidance → tests/cases/run_orphans.rs::only_absent_or_empty_bases_need_cli_guidance
- A nonempty base, including whitespace, passes the presence check → tests/cases/run_orphans.rs::only_absent_or_empty_bases_need_cli_guidance
