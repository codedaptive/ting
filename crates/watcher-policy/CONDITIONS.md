# Watch policy

- detect_wsl caches the platform result and only detects WSL on Linux → tests/platform.rs::wsl_detection_is_cached_and_linux_only
- parse_debounce_env accepts whole milliseconds including surrounding spaces and exponent notation → tests/parse_debounce_env.rs::whole_milliseconds_in_range
- parse_debounce_env accepts both 100 and 60000 milliseconds → tests/parse_debounce_env.rs::whole_milliseconds_in_range
- parse_debounce_env rejects missing, empty and nonnumeric values → tests/parse_debounce_env.rs::anything_else_falls_back_to_the_default
- parse_debounce_env rejects fractional, nonfinite and out-of-range values → tests/parse_debounce_env.rs::anything_else_falls_back_to_the_default
- max_dir_watches accepts positive whole numbers → tests/max_dir_watches.rs::a_positive_whole_number_or_the_default
- max_dir_watches falls back to 50000 for absent or invalid limits → tests/max_dir_watches.rs::a_positive_whole_number_or_the_default
- watch_disabled_reason honors the disable switch ahead of force → tests/watch_disabled_reason.rs::no_watch_disables_and_wins_over_force_watch
- watch_disabled_reason disables automatic watching on Windows drives under WSL only → tests/watch_disabled_reason.rs::auto_disables_on_a_wsl_windows_drive_only
- watch_disabled_reason allows force to override WSL and ignores unrelated values → tests/watch_disabled_reason.rs::force_watch_overrides_the_wsl_rule_and_other_values_do_nothing
- is_windows_drive_mount accepts only single-letter drive mounts → tests/is_windows_drive_mount.rs::single_letter_drive_mounts_only
- WatchOptions::from_env applies an accepted debounce value → tests/watch_options_from_env.rs::applies_an_accepted_override_and_ignores_a_bad_one
- WatchOptions::from_env defaults to two seconds for invalid or absent overrides → tests/watch_options_from_env.rs::applies_an_accepted_override_and_ignores_a_bad_one
- WatchOptions::default leaves the scan callback absent → tests/watch_options_from_env.rs::scan_callback_returns_the_shared_settings
- WatchOptions::clone preserves a callback returning the shared scan settings → tests/watch_options_from_env.rs::scan_callback_returns_the_shared_settings
