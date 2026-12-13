# Fold and overlay paths

- fold_in ignores changes under CCTING_DIR when no scan settings are supplied → tests/layers.rs::fold_skips_the_environment_folder_without_scan_settings
- base_claim rejects a moving base and reports an incomplete job → tests/layers.rs::a_fold_prevents_a_new_base_claim_and_an_incomplete_job_is_reported
- overlay_changes retains sparse paths and removes deleted or missing dirty paths → tests/layers.rs::an_absent_sparse_path_stays_in_the_base_while_deleted_or_dirty_paths_are_removed
