# Conditions

- seen event → file pending: tests/hooks.rs::the_watchers_own_degrade_clears_the_pending_files_and_is_passed_on
- watcher degradation → clear pending state and notify caller: tests/hooks.rs::the_watchers_own_degrade_clears_the_pending_files_and_is_passed_on
- default → only Windows enables metadata comparison: tests/hooks.rs::the_guard_needs_both_the_switch_and_a_record_lookup
- switch off or no lookup → guard absent: tests/hooks.rs::the_guard_needs_both_the_switch_and_a_record_lookup
- switch on and lookup supplied → guard installed: tests/hooks.rs::the_guard_needs_both_the_switch_and_a_record_lookup
- unchanged record → suppress event: tests/hooks.rs::guard_reads_the_supplied_tree
- new or deleted path → deliver event: tests/hooks.rs::guard_reads_the_supplied_tree
