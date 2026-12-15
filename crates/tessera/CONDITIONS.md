# Rule 73 integration
- A cold Python index connects packages, plain modules, dotted and relative imports and a sibling path to a hub → tests/refactor.rs::indexed_workspaces
- A cold Cargo workspace index connects library dependencies to a hub → tests/refactor.rs::indexed_workspaces
- Two fresh reads of one index yield byte-identical answers → tests/refactor.rs::indexed_workspaces
- A function-local import closes exactly one indexed cycle at its source line → tests/refactor.rs::indexed_workspaces

# tessera

- The validation fixture uses the same search result type as the ranker → ../tessera-cli-server-validation/tests/validation/server/nav/query.rs::query_results_and_diagnostics

- Request services pass the blocked state directory contract → tests/requests.rs::blocked_state_directory
