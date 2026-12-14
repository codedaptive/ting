# tool-explore-snapshot

- Unindexed UTF-8 preserves CR, has a fingerprint and is fresh → tests/cases/read_explore_file.rs::reading_source_preserves_cr_and_rejects_missing_or_outside_paths
- A missing indexed file has empty text and is stale → tests/cases/read_explore_file.rs::reading_source_preserves_cr_and_rejects_missing_or_outside_paths
- Missing unindexed source fails with its path → tests/project_handle.rs::missing_unindexed_source_fails
- Invalid UTF-8 fails instead of returning lossy text → tests/cases/source_decode.rs::invalid_utf8_cannot_be_claimed_as_verbatim_lossy_source
- One byte over the indexing limit returns all in-memory text and matches the indexed size stamp → tests/cases/read_explore_file.rs::oversize_sources_retain_their_full_text
- Changing an oversized file's byte count makes it stale → tests/cases/read_explore_file.rs::oversize_sources_retain_their_full_text
- An indexed file matching the source hash is fresh → tests/cases/read_explore_file.rs::indexed_source_uses_the_bytes_returned_by_the_project
- A same-length edit with unchanged time changes the fingerprint and is stale → tests/cases/read_explore_file.rs::indexed_source_uses_the_bytes_returned_by_the_project
- A symbolic link cannot supply source outside the root → tests/cases/read_explore_file.rs::a_link_outside_the_root_cannot_supply_source
- A dangling indexed link fails → tests/cases/read_explore_file.rs::unreadable_indexed_paths_are_not_deletions
- An indexed parent escape fails even when missing → tests/cases/read_explore_file.rs::unreadable_indexed_paths_are_not_deletions
- A directory fails with a source read error → tests/cases/read_explore_file.rs::a_directory_is_a_read_error
