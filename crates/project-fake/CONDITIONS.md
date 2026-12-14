# Project fixtures

The [project contracts](../tool-protocol/CONDITIONS.md#open-project) run in tests/projects.rs.

- FakeProject::new starts with no indexed rows and no layer ids → tests/projects.rs::fake_handle
- open_fake_project accepts an empty path without creating it → tests/projects.rs::fake_handle
- open_fake_project preserves a missing absolute root → tests/projects.rs::fake_handle
- Table::at registers one project and distinguishes roots, folders and opener failures → tests/projects.rs::opens
- with_rows makes one definition visible to graph, traversal and search → tests/projects.rs::populated_project
- An inserted source is available through the same handle → tests/projects.rs::populated_project
- on_close waits until the last reference goes away → tests/projects.rs::close_waits_for_last_reference
- Seeding an overlay exposes the supplied ids in the merged project → tests/projects.rs::overlay_project

- over_base accepts an empty changed-id list without losing the base → tests/projects.rs::unchanged_overlay
- The handle exposes the configured search failure → tests/projects.rs::failed_search

The [tool protocol contracts](../tool-protocol/CONDITIONS.md) also run against these session fixtures.

- Empty and populated listings use exact names → tests/session.rs::listing_checks_exact_membership
- RecordingSync::new records each supplied root and runs the edit once per call → tests/session.rs::sync_applies_each_edit
- Failed edits preserve the root and error → tests/session.rs::failed_edits_are_recorded
- remove_pending deletes the pending file only in the requested root → tests/session.rs::pending_file_is_removed
- restore_source writes the given bytes only when catch-up succeeds → tests/session.rs::source_edits_are_optional
- Missing pending files and unwritable source paths return a sync failure → tests/session.rs::pending_file_is_removed and tests/session.rs::source_edits_are_optional


- An empty table refuses every root and lists no tools → tests/table.rs::empty_session
- Opening a supplied root returns the original handle for that folder → tests/table.rs::projects_by_root_and_folder
- A second folder for the same root has its own handle → tests/table.rs::projects_by_root_and_folder
- Each open attempt records the requested root including misses → tests/table.rs::empty_session
- Registered names use exact membership → tests/table.rs::listed_tools
- Replacing a root and folder returns the replacement on the next open → tests/table.rs::projects_by_root_and_folder

- Select the configured folder, skipping a root registered only in the default folder → tests/table.rs::selects_only_the_serving_folder_without_opening
- Selection records no opens → tests/table.rs::selects_only_the_serving_folder_without_opening

- A linked checkout is admitted → tests/table.rs::linked_and_nested_checkouts
- Reject a nested checkout with an independent store → tests/table.rs::linked_and_nested_checkouts
- Borrowing a linked index identifies both trees → tests/table.rs::linked_and_nested_checkouts
- A builder stops at the nested checkout → tests/table.rs::linked_and_nested_checkouts

- A symbol keeps the supplied name and spans three more lines → tests/projects.rs::graph_rows_and_sources_agree
- graph_files counts definitions once per distinct path → tests/projects.rs::graph_rows_and_sources_agree
- graph_project gives all records matching empty sources → tests/projects.rs::graph_rows_and_sources_agree
- source_project preserves supplied UTF-8 bytes and newlines → tests/projects.rs::graph_rows_and_sources_agree
- source_record hashes the supplied text → tests/projects.rs::graph_rows_and_sources_agree
- pending_project counts an edit until the indexed bytes return → tests/projects.rs::graph_rows_and_sources_agree
