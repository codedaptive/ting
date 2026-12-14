# tool-explore-snapshot

- Reading source preserves cr and rejects missing or outside paths → tests/cases/read_explore_file.rs::reading_source_preserves_cr_and_rejects_missing_or_outside_paths
- Invalid disk UTF8 cannot be claimed as verbatim lossy source → tests/cases/source_decode.rs::invalid_disk_utf8_cannot_be_claimed_as_verbatim_lossy_source
- Missing unindexed source fails → tests/project_handle.rs::missing_unindexed_source_fails
- One byte over the indexing limit still returns all source → tests/cases/read_explore_file.rs::oversize_sources_retain_their_full_text
- A symbolic link cannot supply source outside the root → tests/cases/read_explore_file.rs::a_link_outside_the_root_cannot_supply_source
