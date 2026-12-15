# server-host-hook

- Removes every git variable but the exec path → tests/contracts/environment.rs::removes_every_git_variable_but_the_exec_path
- The callers checkout overrides the supplied path and keeps other arguments → tests/contracts/worktree.rs::the_callers_checkout_overrides_the_supplied_path_and_keeps_other_arguments
- Unrelated calls and unusable input pass silently → tests/contracts/worktree.rs::unrelated_calls_and_unusable_input_pass_silently
