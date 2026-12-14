# tool-session-fake

The Projects and ToolListing conditions live in ../tool-protocol/CONDITIONS.md.

- An empty table refuses every root and lists no tools → tests/session.rs::empty_session
- Opening a supplied root returns the original handle for that folder → tests/session.rs::projects_by_root_and_folder
- A second folder for the same root has its own handle → tests/session.rs::projects_by_root_and_folder
- Each open attempt records the requested root including misses → tests/session.rs::empty_session
- Registered names use exact membership → tests/session.rs::listed_tools
- Replacing a root and folder returns the replacement on the next open → tests/session.rs::projects_by_root_and_folder
