# Rule 73 integration
- A cold Python index connects packages, plain modules, dotted and relative imports and a sibling path to a hub → tests/refactor.rs::indexed_workspaces
- A cold Cargo workspace index connects library dependencies to a hub → tests/refactor.rs::indexed_workspaces
- Two fresh reads of one index yield byte-identical answers → tests/refactor.rs::indexed_workspaces
- A function-local import closes exactly one indexed cycle at its source line → tests/refactor.rs::indexed_workspaces
