# server-host-pinned

- Lists only pinned roots and drops an unpinned one → tests/contracts/registry.rs::lists_only_pinned_roots_and_drops_an_unpinned_one
- Unreadable registry lists no roots → tests/contracts/registry.rs::unreadable_registry_lists_no_roots
- Pin checks follow registry membership → tests/contracts/adapter.rs::holds
- An empty directory is skipped as unindexed → tests/contracts/adapter.rs::holds
- A file cannot be opened as a root → tests/contracts/adapter.rs::holds
- An indexed pin gets an engine hold under the pin contract → tests/contracts/adapter.rs::holds
