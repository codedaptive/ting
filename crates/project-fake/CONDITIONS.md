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

- FakeProject::seeded with seeded rows agrees across traversal, graph, search and source reads → tests/project.rs::live_views
- FakeProject::new with zero writes and no sidecar gives an unrecorded index → tests/project.rs::first_build
- FakeProject::stamp changes completion without replacing the index → tests/project.rs::live_views
- FakeProject::finish publishes new rows and completes the first job → tests/project.rs::first_build
- An empty replacement clears all views and preserves the sidecar → tests/project.rs::live_views
- A second replacement fails without advancing writes → tests/project.rs::live_views
- Table::register separates roots and folders and records rejected opens → tests/project.rs::selected_folders
- Registering a replacement changes only the selected entry → tests/project.rs::selected_folders
- node preserves identity, language and source location → tests/project.rs::live_views
- record hashes nonempty text and records its byte count → tests/project.rs::live_views
- record accepts empty files without symbols → tests/project.rs::first_build
- edge retains the call site and object evidence → tests/project.rs::first_build
- edge omits non-object evidence → tests/project.rs::first_build
- Observed runs the node and edge contracts with failures disabled → tests/project.rs::observed_reads
- Observed records frontiers and document lookups even when a selected lookup fails → tests/project.rs::observed_reads
- FakeProject::put creates and replaces bytes in memory without a disk write or index change → tests/project.rs::working_copy
- Observed seeds once and respects later deletions → tests/project.rs::observed_reads
- pending_call registers one pending edit at the given root and preserves the arguments → tests/project.rs::pending_edit
- revert_edit removes one pending file, then reports zero when absent → tests/project.rs::pending_edit
- revert_edit reports an error for an unremovable edit → tests/project.rs::pending_edit
- Table::at registers only the supplied root in the default and alternate folders → tests/projects.rs::opens
- Publishing a new overlay preserves the base and layer ids → tests/projects.rs::overlay_project
- search_mut exposes failures on both initial and replacement snapshots → tests/projects.rs::failed_search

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

- A linked checkout shares the main store → tests/table.rs::linked_and_nested_checkouts
- A nested checkout has an independent store → tests/table.rs::linked_and_nested_checkouts
- A nested file belongs to the inner checkout → tests/table.rs::linked_and_nested_checkouts

- A symbol keeps the supplied name and spans three more lines → tests/projects.rs::graph_rows_and_sources_agree
- graph_files counts definitions once per distinct path → tests/projects.rs::graph_rows_and_sources_agree
- graph_project gives all records matching empty sources → tests/projects.rs::graph_rows_and_sources_agree
- source_project preserves supplied UTF-8 bytes and newlines → tests/projects.rs::graph_rows_and_sources_agree
- record hashes the supplied text → tests/projects.rs::graph_rows_and_sources_agree
- pending_project counts an edit until the indexed bytes return → tests/projects.rs::graph_rows_and_sources_agree
- restore_pending clears the registered edit → tests/project.rs::pending_edit
- restore_pending rejects an absent path → tests/project.rs::pending_edit
