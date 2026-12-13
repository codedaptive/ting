# Repository admission

- session_call_guard refuses a missing, non-string or blank projectPath with the missing-argument guidance → tests/contracts/guard.rs::a_missing_or_non_string_or_blank_project_path_gets_exactly_the_missing_argument_text
- An absent anchor with a valid path gives restart guidance → tests/contracts/guard.rs::a_session_with_no_anchor_is_told_to_restart
- resolve_repo_anchor and is_inside_anchor admit the repository, its children and missing descendants → tests/contracts/guard.rs::the_root_a_subdirectory_a_missing_path_and_a_sibling_worktree_are_inside
- Linked worktrees share the same boundary in both directions → tests/contracts/guard.rs::the_root_a_subdirectory_a_missing_path_and_a_sibling_worktree_are_inside
- Unrelated directories, filesystem root and nested repositories return guidance naming the anchor → tests/contracts/guard.rs::a_plain_directory_the_filesystem_root_and_a_nested_repository_are_outside
- Relative paths resolve from the launch directory and cannot escape the repository → tests/contracts/guard.rs::a_relative_project_path_resolves_against_the_launch_directory
- Links into other repositories are outside → tests/contracts/guard.rs::a_link_inside_the_repository_to_another_repository_is_outside
- Outside git the launch directory is its own anchor and includes missing descendants → tests/contracts/plain.rs::outside_git_the_launch_directory_and_below_are_inside_and_a_lookalike_sibling_is_not
- A lookalike sibling or link escaping a plain directory is outside → tests/contracts/plain.rs::outside_git_the_launch_directory_and_below_are_inside_and_a_lookalike_sibling_is_not
- index_root_admission accepts an index inside the boundary → ../server-core/tests/services.rs::index_boundary
- index_root_admission refuses an outside index before opening it → ../server-core/tests/services.rs::index_boundary
