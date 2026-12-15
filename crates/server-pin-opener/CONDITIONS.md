# Pin opener

- Opens indexed roots in list order and skips open roots → tests/open.rs::opens_indexed_roots_in_list_order_and_skips_open_roots
- List failure produces no open or log → tests/open.rs::list_failure_produces_no_open_or_log
- Same failure is logged once and changed reason logs immediately → tests/open.rs::same_failure_is_logged_once_and_changed_reason_logs_immediately
- Logging a skip does not prevent opening the next root → tests/open.rs::logging_a_skip_does_not_prevent_opening_the_next_root
- Stop during open prevents later roots and new passes → tests/open.rs::stop_during_open_prevents_later_roots_and_new_passes
