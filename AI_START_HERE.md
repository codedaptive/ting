# Using Ting from a coding agent

Ting indexes a project's definitions and the links between them. Use it to follow a call across files,
check the impact of an edit or find code to refactor. The command-line program and the
Model Context Protocol (MCP) server are both named `ccting`.

## Start with the working copy

Use the root of the checkout you were asked to work in. A Git worktree has its own files and index,
even when another checkout shares the same history. Run `ccting status` there to inspect the index.
If the project owner has not enabled indexing, use your usual file tools. See
[First run](README.md#first-run) when the user wants to set up Ting.

Launch the MCP client in the repository. Pass the absolute working-copy root as `projectPath` on
**every tool call**. The session covers that repository and its Git worktrees. For another repository,
start a session there.

## Trace a question with explore

Start with `explore` (shown as `mcp__ccting__explore` in some clients). Give it a question with
recognizable code terms, filenames or a sequence of symbol names. A symbol is a named definition,
such as a function or type.

For example, to see how Ting handles installer options, pass these arguments to `explore`.
Replace `<root>` with the absolute path of your Ting checkout.

```json
{
  "projectPath": "<root>",
  "query": "install_command parse_install_args set_value",
  "maxFiles": 4
}
```

Read the call path alongside the source grouped by file. Here the installer calls the parser,
which passes options with values to `set_value`. For a change to `--target`, check how that function
selects the client and how the parser handles invalid input. Use the returned source directly.
Request a specific file or definition with `node` when you need more context.

To make the same request from the project root in a shell, use either form.

```sh
ccting explore --max-files 4 "install_command parse_install_args set_value"
ccting botlink call explore --projectPath "$PWD" --query "install_command parse_install_args set_value" --maxFiles 4
```

The first prints the answer for a terminal. The second runs one MCP operation and prints JSON.

## Choose a follow-up

| Need | MCP tools | How to use the answer |
|---|---|---|
| Pick the right definition | `search`, `node`, `files`, `grep` | Compare paths and enclosing symbols. Use the symbol ID when names collide. |
| Trace a dependency | `callers`, `callees`, `impact`, `suspects` | Inspect both ends of calls marked `[name only]` before editing. |
| Review a branch | `blast`, `orphans` | Check dependents of changed lines and new definitions with no callers found. |
| Plan a rename or deletion | `symbol`, `symbols_in`, `references`, `reachable`, `orphaned_by` | Compare the definition, uses and potential external callers. Review matches by name separately. |
| Check a proposed edit | `module_path`, `imports`, `inline_check`, `parse_check` | Inspect module boundaries and call sites, then check proposed text before writing. |
| Refresh after an edit | `changed`, `status` | Check which paths the server accepted and the state of the index. |

For command-line equivalents, see the [command guide](README.md#commands). For example,
`ccting query parse_install_args` searches by name and `ccting impact parse_install_args`
follows dependencies outward.

## Review a refactoring suggestion

Call `refactor_candidates` to rank structural changes. A unit is a Rust crate or Python package.
Omit `units` to consider the whole project. This example asks for all candidates involving two
crates from Ting's installer.

```json
{
  "projectPath": "<root>",
  "units": ["cli-host-harness", "cli-host-install"],
  "all": true
}
```

Review the [candidate kinds](README.md#find-refactoring-candidates) and the `evidence` behind each
suggested `fix`. For example, an `around` result names both the direct use and the wrapper that the
caller could use. Read both before recommending a change. Compare `shown` and `total`, and check
`completeness.reasons` for context about the ranking.

## Control scope and freshness

- **Tool selection.** By default, `tools/list` shows only `explore`. All registered tools are callable.
  A nonempty `CCTING_MCP_TOOLS` replaces that default and restricts calls to the listed names.
  Include `explore` explicitly, for example `CCTING_MCP_TOOLS=explore,node,impact,refactor_candidates`.
- **Search scope.** For a session focused on part of the repository, pass `"scope": "repo"` to
  `explore` or `search` to include the whole repository. `callers` and `impact` include dependents
  outside the focus in a separate section. Set focus with repeated `--focus` options on
  `ccting serve --mcp` or the `Ccting-Focus` HTTP header.
- **Index state.** The index revision and write count identify the snapshot behind an answer.
  Pass `"fresh": true` to request a sync before an MCP answer. From the terminal,
  `ccting checkpoint --fresh` checks the working tree after requesting a sync. If the response
  lists pending files, read those files directly before editing or retry after `ccting sync`.

Run `ccting stats` for seven days of estimated token savings by repository and in total.
Use `ccting stats --since 24h --json` for the last day in JSON.

## Connect another MCP client

For HTTP, use the URL shown by `ccting daemon`. Send the absolute launch directory in
`Ccting-Launch-Dir` when the client initializes the session. `Ccting-Tools` takes a comma-separated
list of tool names. `Ccting-Focus` takes a comma-separated list of repository-relative directories.

For a client that starts an MCP process, use this entry in a configuration that accepts
`mcpServers`. The client must be able to find `ccting` on its `PATH`.

```json
{
  "mcpServers": {
    "ccting": {
      "command": "ccting",
      "args": ["serve", "--mcp"]
    }
  }
}
```

## Set up Ting for a user

Follow [Install](README.md#install) and [Connect a coding agent](README.md#connect-a-coding-agent).
Keep setup within the requested project and clients. The installer supports Claude Code, Codex
and Grok Build. Grok Build uses the stdio relay and needs `grok` on PATH for MCP setup.

- Use `ccting init .` in the project root. When file watching is off, `-y` accepts installation
  of Git sync hooks. Leave the choice interactive unless the user wants those defaults.
- Select the requested client and mode explicitly. For example, `ccting install --target codex --mode mcp`
  adds the server entry. Add `--no-place` to keep the binary in its current location.
- Verify the executable with `ccting --version`, the project with `ccting status`, and the connection
  with an `explore` call from the configured client using a name from the project.
- Report the index location, any hooks, client changes and login service. The server is shared across
  sessions. Reserve shutdown and [removal](README.md#local-state-and-removal) for explicit requests.

For work on Ting itself, use the [source map](docs/README.md) and [contributor guide](CONTRIBUTING.md).
