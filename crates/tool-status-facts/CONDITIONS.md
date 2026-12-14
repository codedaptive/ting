# tool-status-facts

- Tools status changes excludes configured folder from added count → tests/contracts/config.rs::rit_tools_status_changes_excludes_configured_folder_from_added_count
- Reads the counts by name the size and the latest indexing → tests/contracts/counts.rs::rit_reads_the_counts_by_name_the_size_and_the_latest_indexing
- An empty index has no latest time and no sidecar says so → tests/contracts/counts.rs::rit_an_empty_index_has_no_latest_time_and_no_sidecar_says_so
- Tools status changes an empty index keeps an injected zero measurement in the facts → tests/contracts/counts.rs::rit_tools_status_changes_an_empty_index_keeps_an_injected_zero_measurement_in_the_facts
- Tools status changes an undecodable file hash leaves the count unknown and keeps the latest time → tests/contracts/counts.rs::rit_tools_status_changes_an_undecodable_file_hash_leaves_the_count_unknown_and_keeps_the_latest_time
- Tools status facts carry the measured two one three counts → tests/contracts/measurement.rs::rit_tools_status_facts_carry_the_measured_two_one_three_counts
- Tools status facts leave the count unknown when nothing is answered → tests/contracts/measurement.rs::rit_tools_status_facts_leave_the_count_unknown_when_nothing_is_answered
- Tools status facts leave the count unknown when the measure fails → tests/contracts/measurement.rs::rit_tools_status_facts_leave_the_count_unknown_when_the_measure_fails
- Tools status facts hand the measure the trusted root reader and no config defaults once → tests/contracts/measurement.rs::rit_tools_status_facts_hand_the_measure_the_trusted_root_reader_and_no_config_defaults_once
- Tools status facts skip the measure when the latest time read fails → tests/contracts/measurement.rs::rit_tools_status_facts_skip_the_measure_when_the_latest_time_read_fails
- Measurement receives the open graph → tests/project_handle.rs::measurement_receives_the_open_graph
