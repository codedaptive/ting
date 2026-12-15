# cli-host-engine

- No program or a state dir it cannot name gives no builder → tests/cases/serve_builder_tests.rs::no_program_or_a_state_dir_it_cannot_name_gives_no_builder
- A program and a state dir give a builder that has not started → tests/cases/serve_builder_tests.rs::a_program_and_a_state_dir_give_a_builder_that_has_not_started
- The engine releases each row in its own folder → tests/cases/serve_builder_tests.rs::zit_the_engine_releases_each_row_in_its_own_folder
- Opens projects from their index and without a builder has none → tests/cases/serve_engine_tests.rs::rit_opens_projects_from_their_index_and_without_a_builder_has_none
- With a builder the engine asks it and the table releases through it → tests/cases/serve_engine_tests.rs::with_a_builder_the_engine_asks_it_and_the_table_releases_through_it
- A pinned root survives the idle close and an unpinned peer does not → tests/cases/serve_engine_tests.rs::rit_a_pinned_root_survives_the_idle_close_and_an_unpinned_peer_does_not
- Open in a named folder opens over the base stack in that folder → tests/cases/serve_engine_tests.rs::rit_open_in_a_named_folder_opens_over_the_base_stack_in_that_folder
- Open of an unindexed folder is none → tests/cases/served_hook_engine_tests.rs::rit_open_of_an_unindexed_folder_is_none
- Open reads the index in the engines folder → tests/cases/served_hook_engine_tests.rs::rit_open_reads_the_index_in_the_engines_folder
- Rebuild in progress reads the lock in the engines folder → tests/cases/served_hook_engine_tests.rs::rit_rebuild_in_progress_reads_the_lock_in_the_engines_folder
- The served hook uses any valid handle and refuses a failed open → tests/cases/served_hook_engine_tests.rs::accepts_a_project_without_an_indexed_type
- Opening and closing a registered project passes the HookEngine suite: tests/cases/served_hook_engine_tests.rs::project_access
- Home as the root gives no subprojects: tests/store_probes.rs::rit_home_as_the_root_gives_no_subprojects
- Probes read only the requests folder: tests/store_probes.rs::rit_probes_read_only_the_requests_folder
- Workspace discovery passes the FrontloadProbes suite: tests/store_probes.rs::workspace_and_index
