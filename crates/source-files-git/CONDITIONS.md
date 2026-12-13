# Source git

- discover_embedded_repo_roots returns visible roots with a trailing slash → tests/embedded.rs::opting_in_moves_a_clone_from_ignored_repos_to_discovered_roots
- discover_embedded_repo_roots includes opted-in clones and skips dependencies → tests/embedded.rs::opting_in_moves_a_clone_from_ignored_repos_to_discovered_roots
- find_unindexed_ignored_repos suggests ignored clones until opted in → tests/embedded.rs::opting_in_moves_a_clone_from_ignored_repos_to_discovered_roots
- collect_git_files prefixes visible files and skips ignored files → tests/embedded.rs::listings_require_a_repository
- collect_git_files returns None when listing fails → tests/embedded.rs::listings_require_a_repository
- discover_embedded_repo_roots_with returns no roots outside a repository → tests/embedded.rs::listings_require_a_repository
- find_unindexed_ignored_repos returns no suggestions outside a repository → tests/embedded.rs::listings_require_a_repository
- is_ignored_by_enclosing_repo recognizes an ignored subdirectory → tests/embedded.rs::listings_require_a_repository
- is_ignored_by_enclosing_repo treats a failed query as visible → tests/embedded.rs::listings_require_a_repository
- list_git_ignored_directories returns ignored folders with trailing slashes → tests/embedded.rs::listings_require_a_repository
- list_git_ignored_directories returns no paths on failure → tests/embedded.rs::listings_require_a_repository
