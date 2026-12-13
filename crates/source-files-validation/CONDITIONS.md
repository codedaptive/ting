# Source validation

- parse_config defaults for unreadable and missing files → tests/settings.rs::missing_malformed_and_non_object_settings_use_defaults
- parse_config defaults for malformed or non-object JSON → tests/settings.rs::missing_malformed_and_non_object_settings_use_defaults
- parse_config normalizes keys and keeps the last valid language → tests/settings.rs::overrides_use_normalized_keys_and_keep_the_last_valid_language
- parse_config trims valid patterns in order and drops invalid entries → tests/settings.rs::pattern_lists_trim_strings_and_drop_invalid_entries_in_order
