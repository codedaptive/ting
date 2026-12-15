# ProjectBuilder

- Releasing an idle root does not create a hold → src/contracts.rs::project_builder
- stop is permanent and repeatable → src/contracts.rs::project_builder
- ensure and ensure_in after stop return no index and no guidance → src/contracts.rs::project_builder
- freshness and freshness_in after stop have no hold → src/contracts.rs::project_builder
- sync and sync_in after stop return no job → src/contracts.rs::project_builder
- sync_paths and sync_paths_in after stop accept no batch → src/contracts.rs::project_builder
- seed and seed_in after stop give no outcome → src/contracts.rs::project_builder
- init and init_with_progress after stop send no progress or result → src/contracts.rs::project_builder
- index and index_with_progress after stop send no progress or result → src/contracts.rs::project_builder
- remove_index after stop declines either folder → src/contracts.rs::project_builder
- release and release_in after stop remain harmless → src/contracts.rs::project_builder
- register after stop declines the layer → src/contracts.rs::project_builder
- catch_up_layer after stop declines even a zero timeout → src/contracts.rs::project_builder
- run_maintenance after stop declines the window → src/contracts.rs::project_builder
