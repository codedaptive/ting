# Source paths

- is_index_folder recognizes fixed and custom names and rejects invalid names → tests/paths.rs::skips_the_given_folder_and_always_the_ccting_and_codegraph_folders
- root_relative_path resolves relative and absolute paths under the root → tests/paths.rs::reads_each_path_form_from_the_root
- root_relative_path returns an empty name for the root → tests/paths.rs::reads_each_path_form_from_the_root
- root_relative_path rejects attempts to leave the root → tests/paths.rs::reads_each_path_form_from_the_root
- env_index_folder passes the current environment value to the folder policy → tests/paths.rs::environment_folder
