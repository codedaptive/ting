# Conditions

- default folder → no key: tests/keys.rs::folder_key_names_only_a_folder_other_than_the_default
- named folder → retain its name: tests/keys.rs::folder_key_names_only_a_folder_other_than_the_default
- mark ready → change only the current process record: tests/locks.rs::mark_writer_ready_in_marks_only_this_process_record
- alias of held folder → respect lock: tests/locks.rs::try_acquire_writer_lock_in_keeps_a_named_folder_alias_holder_but_replaces_a_copy
- copied lock → replace: tests/locks.rs::try_acquire_writer_lock_in_keeps_a_named_folder_alias_holder_but_replaces_a_copy
- named acquisition → lock only that folder: tests/locks.rs::try_acquire_writer_lock_in_takes_the_lock_in_the_named_folder_only
