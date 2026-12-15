# cli-host-files

- Changed binary is not replaced: tests/cases/place_binary_tests.rs::zit_changed_binary_is_not_replaced
- Running binary gets a digest: tests/cases/place_binary_tests.rs::zit_running_binary_gets_a_digest
- Places an executable copy and replaces only its own: tests/cases/place_binary_tests.rs::zit_places_an_executable_copy_and_replaces_only_its_own
- Unreadable item path is an error not gone: tests/cases/remove_item_tests.rs::zit_unreadable_item_path_is_an_error_not_gone
- File removal requires matching digest: tests/cases/remove_item_tests.rs::zit_file_removal_requires_matching_digest
- Removes only what is still as placed: tests/cases/remove_item_tests.rs::zit_removes_only_what_is_still_as_placed
- Retires recorded items install does not place: tests/cases/retire_unplaced_items_tests.rs::zit_retires_recorded_items_install_does_not_place
- Dangling skill link is left untouched: tests/cases/write_skill_tests.rs::zit_dangling_skill_link_is_left_untouched
- Skill digest guards replacement and is recorded: tests/cases/write_skill_tests.rs::zit_skill_digest_guards_replacement_and_is_recorded
- Recorded skill needs a matching digest and regular file: tests/cases/write_skill_tests.rs::zit_recorded_skill_needs_a_matching_digest_and_regular_file
