# Ting documentation

- [Install Ting](../README.md#install) and [ask your first question](../README.md#first-run).
- [Look up a command](../README.md#commands) or [interpret refactoring candidates](../README.md#find-refactoring-candidates).
- [Connect a coding agent](../README.md#connect-a-coding-agent) and [make MCP calls](../AI_START_HERE.md).
- [Review local data and security](../SECURITY.md), [read the changelog](../CHANGELOG.md) or
  [build from source](../CONTRIBUTING.md#build-from-source).

## Source map

Ting is a Rust workspace. A crate is a Rust library or executable. The
[workspace manifest](../Cargo.toml) defines the shared version and dependencies.
The [executable package](../crates/tessera/Cargo.toml) and its binary are both named `ccting`.

### How a question reaches the graph

1. [The entry point](../crates/tessera/src/main.rs) connects the command dispatcher to the server,
   the installer and the index builder. [The dispatcher](../crates/cli-dispatch/src/run.rs) selects a
   command. [Working-directory routes](../crates/cli-routes/src/cwd_route.rs) include `explore`
   and `refactor-candidates`.
2. [The command client](../crates/cli-support-requests/src/ask_server_tool.rs) sends tool requests
   to the local server. Agent clients use the Model Context Protocol (MCP) over
   [HTTP](../crates/server-host-transport/src/http/) or the [standard input and output relay](../crates/server-host-proxy/).
   The shared server library, `ccsrvlib`, supplies process management, locking and local communication.
3. [Session handling](../crates/server-host-session/) keeps each request in its repository.
   [Tool selection](../crates/server-core-allowlist/) controls what clients can list and call.
   The [registry](../crates/cli-registry/src/tool_registry.rs) connects tool names to their handlers.
4. Handlers use [symbol search](../crates/search/), [graph reads](../crates/graph-reader/) and
   [graph traversal](../crates/graph-traversal/) to find definitions and follow links.

### Two requests to trace

| Request | Where to start | Where the answer comes from |
|---|---|---|
| `ccting explore` → `explore` | [CLI options](../crates/cli-nav-context/src/explore_command.rs) and [MCP arguments](../crates/tool-explore-controller/src/explore_definition.rs) | The [controller](../crates/tool-explore-controller/) gathers matches. [Call paths](../crates/tool-explore-flow/) and [source excerpts](../crates/tool-explore-source/) feed the [renderer](../crates/tool-explore-render/). |
| `ccting refactor-candidates` → `refactor_candidates` | [CLI options](../crates/cli-host/src/lib.rs) and [MCP registration](../crates/cli-registry/src/tool_registry/refactor.rs) | [Unit discovery](../crates/resolve-paths/src/units.rs) groups Rust and Python code. The [ranking logic](../crates/refactor-candidates/) analyzes dependencies and function bodies. The [tool](../crates/tool-refactor/) handles selection and display. |

### How code enters the index

1. The [builder service](../crates/builder-service/) accepts indexing requests. The
   [job runner](../crates/builder-jobs/src/runner.rs) takes work from the [queue](../crates/builder-queue/).
   [Full builds](../crates/index-build/) and [incremental syncs](../crates/index-engine/src/sync_repo.rs) update a working copy.
2. [File discovery](../crates/source-files/) selects source files. [Language detection](../crates/source-model/src/language/detect_language.rs)
   and the [extractors](../crates/extract/) turn source into definitions and references using the
   [parsing kernel](KERNEL.md).
3. [Reference resolution](../crates/resolve-store-driver/) links uses to definitions.
   The [store](../crates/store/) keeps the graph in SQLite. The [search writer](../crates/search-writer/)
   updates the data used to look up symbols by name.
4. The [watcher](../crates/watcher/) observes edits. The [sync driver](../crates/watch-sync-driver/)
   schedules updates. [Worktree discovery](../crates/repo-state-worktrees/) and
   [index seeding](../crates/builder-seed/) let a new working copy start from a sibling's index.

## Design references

The [server specification](SPEC-ting-server.md) defines session scope, index freshness, worktree behavior
and the ranking of refactoring candidates in rule 73. The [decision records](adr/README.md) explain the
design choices. See the [small-files charter](CHARTER-small-code-files-2026-10-30.md) for code organization
and [NOTICE](../NOTICE) for third-party attribution.
