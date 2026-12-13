# Conditions

- bare_call_receiver has no receiver for missing files and bare calls: tests/targets.rs::written_receiver_controls_self_matches_only
- bare_call_receiver normalizes this and retains a foreign receiver: tests/targets.rs::written_receiver_controls_self_matches_only
- is_browser_host_global accepts window as a receiver and rejects arbitrary names: tests/targets.rs::written_receiver_controls_self_matches_only
- is_collapsed_self_recursion rejects empty links and call expressions: tests/targets.rs::written_receiver_controls_self_matches_only
- is_collapsed_self_target rejects a self match on another object: tests/targets.rs::written_receiver_controls_self_matches_only
- is_collapsed_self_target preserves another target, an unreadable site and explicit recursion: tests/targets.rs::written_receiver_controls_self_matches_only
- is_js_super_call_language accepts the four JS and TS dialects and excludes Vue: tests/targets.rs::super_calls_use_the_written_location_and_three_line_window
- is_js_super_call_site rejects missing text and an unrelated source column: tests/targets.rs::super_calls_use_the_written_location_and_three_line_window
- is_js_super_call_site accepts the third line and refuses the fourth: tests/targets.rs::super_calls_use_the_written_location_and_three_line_window
- is_js_super_call_site rejects a partial member name and an unsupported language: tests/targets.rs::super_calls_use_the_written_location_and_three_line_window
