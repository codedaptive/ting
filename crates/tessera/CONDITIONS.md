# Rule 73 integration
- A cold Python index connects packages, plain modules, dotted and relative imports and a sibling path to a hub → tests/refactor.rs::indexed_workspaces
- A cold Cargo workspace index connects library dependencies to a hub → tests/refactor.rs::indexed_workspaces
- Two fresh reads of one index yield byte-identical answers → tests/refactor.rs::indexed_workspaces
- A function-local import closes exactly one indexed cycle at its source line → tests/refactor.rs::indexed_workspaces

# tessera

- The validation fixture uses the same search result type as the ranker → ../tessera-cli-server-validation/tests/validation/server/nav/query.rs::query_results_and_diagnostics

- Request services pass the blocked state directory contract → tests/requests.rs::blocked_state_directory

## Dependency boundaries

- Every workspace package declares a supported kind and only the program and its suites claim program → tests/house.rs::dependency_boundaries
- Every forbidden dependency has a reason and removed edges cannot remain listed → tests/house.rs::dependency_boundaries
- Test depth above three links needs a recorded limit outside the program suites → tests/house.rs::dependency_boundaries
- All six kinds accept only their permitted dependencies → tests/house.rs::kind_table
- Implementations can use their own interfaces only → tests/house.rs::kind_table
- Stand-ins and contract features are test-only → tests/house.rs::test_dependencies
- Real implementations cannot enter logic through dev-dependencies → tests/house.rs::test_dependencies
- Removed edges cannot be traded for new ones → tests/house.rs::exceptions_only_shrink
- Existing depths can fall but cannot rise or transfer to a different crate → tests/house.rs::exceptions_only_shrink
- Renamed, optional and platform-specific build links count by local path, with dev links followed only at the root → tests/house.rs::local_declarations
