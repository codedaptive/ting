# Test tools

- echo registers under its given name and reports the supplied path, focus, arguments and anchor → tests/tools.rs::calls
- FailingTool reports a fault instead of a successful result → tests/tools.rs::calls
- A listing-only tool retains its stale schema name and declines calls → tests/tools.rs::probes
- The session probe rejects plain calls and reports trusted context → tests/tools.rs::probes
- Per-session calls accumulate until the slot is dropped → tests/tools.rs::probes
- An opening probe counts the call and opens the requested project → tests/tools.rs::probes
- Only the matching tool, path and folder are uncovered → tests/tools.rs::commands
- A command identifies its registration or reports the selected root and sync availability → tests/tools.rs::commands
