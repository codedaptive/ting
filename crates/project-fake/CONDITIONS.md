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
