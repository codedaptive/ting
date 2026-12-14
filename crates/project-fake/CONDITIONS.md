# Project fixtures

The [project contracts](../tool-protocol/CONDITIONS.md#open-project) run in tests/projects.rs.

- FakeProject::new starts with no indexed rows and no layer ids → tests/projects.rs::fake_handle
- open_fake_project accepts an empty path without creating it → tests/projects.rs::fake_handle
- open_fake_project preserves a missing absolute root → tests/projects.rs::fake_handle
- Table distinguishes roots, folders and opener failures → tests/projects.rs::opens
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
