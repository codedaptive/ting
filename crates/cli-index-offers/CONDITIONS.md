# cli-index-offers

- The offer warns and hints and a declined prompt writes nothing: tests/cases/offer_for_repos_tests.rs::zit_the_offer_warns_and_hints_and_a_declined_prompt_writes_nothing
- Running watcher is silent and a plain directory gets manual guidance: tests/cases/offer_watch_fallback_tests.rs::rit_running_watcher_is_silent_and_a_plain_directory_gets_manual_guidance
- Yes installs owned hooks and an existing install is not offered again: tests/cases/offer_watch_fallback_tests.rs::rit_yes_installs_owned_hooks_and_an_existing_install_is_not_offered_again
- Cancelling or selecting manual never installs a hook: tests/cases/offer_watch_fallback_tests.rs::rit_cancelling_or_selecting_manual_never_installs_a_hook
- The prompt lists both choices and answer two gives manual guidance: tests/cases/offer_watch_fallback_tests.rs::rit_the_prompt_lists_both_choices_and_answer_two_gives_manual_guidance
- End of input an interrupt and an escape each skip the offer: tests/cases/offer_watch_fallback_tests.rs::rit_end_of_input_an_interrupt_and_an_escape_each_skip_the_offer
- Answer one installs the default hooks after the prompt: tests/cases/offer_watch_fallback_tests.rs::rit_answer_one_installs_the_default_hooks_after_the_prompt
- A hooks folder that cannot be created is a warning and no hook is written: tests/cases/offer_watch_fallback_tests.rs::rit_a_hooks_folder_that_cannot_be_created_is_a_warning_and_no_hook_is_written
- A non shell hook is left unchanged and named after the others install: tests/cases/offer_watch_fallback_tests.rs::rit_a_non_shell_hook_is_left_unchanged_and_named_after_the_others_install
