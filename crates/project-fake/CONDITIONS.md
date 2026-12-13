# Project stand-ins

The [handle and table contracts](../tool-protocol/CONDITIONS.md#tool-and-session-interfaces) run here.

- open_fake_project opens an empty path unchanged → tests/projects.rs::fake_handle
- A missing path needs no directory or database → tests/projects.rs::fake_handle
- Table accepts different roots and exercises the closed child and unavailable folder fixtures → tests/projects.rs::opens
