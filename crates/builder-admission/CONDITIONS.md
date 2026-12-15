# Conditions

- home, parent of home or filesystem root → unsafe: tests/approval.rs::admit_cold_build_refuses_a_moved_root_a_plain_root_now_in_git_an_unsafe_root_and_admits_a_plain_directory
- ordinary directory → admit: tests/approval.rs::admit_cold_build_refuses_a_moved_root_a_plain_root_now_in_git_an_unsafe_root_and_admits_a_plain_directory
- plain root acquired a repository → Git refusal before home check: tests/approval.rs::admit_cold_build_refuses_a_moved_root_a_plain_root_now_in_git_an_unsafe_root_and_admits_a_plain_directory
- worktree approval → permit repository: tests/approval.rs::admit_cold_build_refuses_a_moved_root_a_plain_root_now_in_git_an_unsafe_root_and_admits_a_plain_directory
- replaced root → reject before checking repository: tests/approval.rs::admit_cold_build_refuses_a_link_to_another_directory_as_moved
- plain directory under a repository → refuse: tests/approval.rs::repository_ancestor
- worktree → skip ownership checks: tests/approval.rs::repository_ancestor
- missing directory → refuse: tests/approval.rs::repository_ancestor
