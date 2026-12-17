<img src="docs/assets/ting-hero.png" alt="Code Chi Ting" width="100%">

# Code Chi Ting

Ting builds a local map of your code. It indexes named definitions such as functions, classes and methods
(*symbols*) and links them through calls, imports and inheritance. This map is a **code knowledge graph**.
Use it to trace a request through several files, find callers before changing a function, or see which tests
a change might affect.

The `ccting` command and coding agents use the same graph through one server on your machine.
Agents connect through the Model Context Protocol (MCP).

**Platforms** · macOS | Linux | Windows

Ting reads source files directly and uses Git to compare revisions and identify worktrees.
It indexes Rust, Python, JavaScript, TypeScript, Go, Java, C, C++, C#, Swift, Kotlin, Ruby, PHP
and [other languages](crates/shared-model/src/language.rs).

[Install](#install) · [First run](#first-run) · [Commands](#commands) ·
[Refactoring](#find-refactoring-candidates) · [Agent setup](#connect-a-coding-agent) · [Documentation](docs/README.md)

## Install

### macOS and Linux

Install with Homebrew on either platform.

```sh
brew install codedaptive/codechi/ccting
```

You can also download and review [install.sh](install.sh), then run `sh install.sh`.
The script checks the signature on the release checksums and verifies the archive. It uses an installed
copy of minisign or fetches a pinned copy for this run. On macOS it also checks the developer signature.
It puts the executable in `~/.ccting/bin` and links it into `~/.local/bin`. Include the latter in your `PATH`.

### Windows

Download and review [install.ps1](install.ps1). From the folder containing the script, run

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

The policy setting applies to this invocation. The script verifies the download, places `ccting.exe`
in `%LOCALAPPDATA%\ccting\bin` and adds that folder to your user `PATH`. Open a new terminal.

Both scripts select the latest release by default. Set `CCTING_VERSION` to choose a release tag or
`CCTING_INSTALL_DIR` to choose the destination. You can also download a
[release archive](https://github.com/codedaptive/ting/releases) or [build from source](CONTRIBUTING.md#build-from-source).

## First run

From the root of the project you want to explore, run

```sh
ccting --version
ccting init .
ccting status
ccting explore "How does the program handle command line arguments?"
```

`init` starts the local server and builds the project's index. `status` shows what it indexed.
For a more precise answer, include names or filenames from your project in the question.

In **Ting's own checkout**, you can trace how the installer reads its options.

```sh
ccting explore "install_command parse_install_args set_value"
ccting callers parse_install_args
ccting node --file crates/cli-host-harness/src/parse_install_args.rs
```

The first command asks for the call path and the relevant source, grouped by file. Follow the calls from
`install_command` into `parse_install_args`, then into `set_value`, which handles options such as `--target`.
The second command checks who calls the parser. The third shows the file with line numbers and its dependents.

## Commands

Angle brackets mark values you supply. Run `ccting --help` for an overview. Use
`ccting explore --help` or `ccting refactor-candidates --help` to see options for those commands.

### Navigate a project

| Command | Question |
|---|---|
| `ccting explore <query...>` | Which definitions, source and call paths explain this question? Use `--max-files <n>` to set the maximum number of source files. |
| `ccting context <task...>` | Which symbols, relationships and code blocks relate to this task? |
| `ccting query <name>` | Which symbols match this name? |
| `ccting node <name>` | Where is it defined, what calls it and what does it call? Use `--file <path>` to pick a definition. |
| `ccting callers <symbol>` | Who calls it? |
| `ccting callees <symbol>` | What does it call? |
| `ccting implementations <symbol>` | Which types implement this interface or extend this class? |
| `ccting files` | Which files are in the index? |
| `ccting grep <pattern>` | Which symbols contain this text? Use `--fixed` for a literal string. |
| `ccting cycles` | Which files import each other in a cycle? |

### Review a change

| Command | What to look for |
|---|---|
| `ccting impact <symbol>` | Code that depends on a symbol, directly or through other symbols. |
| `ccting affected <files...>` | Test files linked to the changed files. Use `--stdin` to read paths from standard input. |
| `ccting blast --base <ref>` | Dependents of lines changed relative to a Git reference, grouped by directory. |
| `ccting orphans --base <ref>` | Symbols added since the common ancestor of that reference and HEAD for which Ting found no callers. |
| `ccting suspects` | Calls that Ting linked to a definition by name alone. |

A link in the graph is also called an *edge*. When a call is marked `[name only]`, inspect the definition
and the caller's imports before relying on the link. Two modules can use the same function name.

### Find refactoring candidates

`ccting refactor-candidates` ranks structural changes by how widely and how deeply dependencies
affect other units' tests. Here a **unit** means a Rust crate or a Python package. Start with the whole project
or select units by name or directory. For example, in Ting's checkout you can review the installer crates.

```sh
ccting refactor-candidates
ccting refactor-candidates --unit cli-host-harness cli-host-install --all --json
```

| Kind | What Ting found | What to review |
|---|---|---|
| `deep` | A dependency cycle or a chain longer than three links. | The link that closes the cycle or the first dependency in the chain. |
| `around` | Code calls an underlying item directly despite depending on a public wrapper for it. | Whether the caller can use the wrapper. |
| `duplicate` | Bodies of at least 25 tokens match after normalizing whitespace and local names. | The copies and the lowest shared library that could own one implementation. |
| `misplaced` | All callers of a public function are in another unit, or they share a lower-level dependency. | Whether it belongs with its callers or in a shared dependency. |
| `hub` | Other units depend directly on code that opens files, databases, sockets or processes. | Whether callers can depend on an interface and let the program choose the implementation. |

Ting shows up to 50 candidates by default, highest weight first. `--all` returns the full ranking. In JSON, each entry in
`candidates` includes the `kind`, `unit`, affected `items`, supporting `evidence`, suggested `fix` and
`weight`. Compare `shown` with `total` and check `completeness` before drawing conclusions.
The command reports suggestions and leaves the source unchanged.

### Prepare an edit

These commands also supply the code editor [Code Chi Xiu](https://github.com/codedaptive/xiu) with
source locations and relationships. Use `--json` for scripts. Where a name matches several definitions,
choose a symbol ID from the results.

| Command | Result |
|---|---|
| `ccting symbol <symbol>` | Source, line and byte ranges, and the file hash. |
| `ccting symbols-in <file>` | The symbols defined in a file and their ranges. |
| `ccting references <symbol>` | Occurrences of the name, including the definition and uses. |
| `ccting reachable <symbol>` | Calls, references and tests that reach the symbol, with possible external callers flagged. |
| `ccting orphaned-by <symbols...>` | Other symbols that would lose their remaining uses after a deletion. |
| `ccting module-path <file> <language>` | How another file refers to the module in Rust or Python. |
| `ccting imports <file>` | Rust or Python imports in source order. |
| `ccting inline-check <symbol>` | Call sites and whether a Rust or Python function can be inlined. |
| `ccting parse-check <file>` | Syntax errors in proposed text read from standard input, using the file's language. |
| `ccting changed <paths...>` | Which files Ting accepted or refused when refreshing their index entries after an edit. |

## Connect a coding agent

After installing the executable, run `ccting install` to choose detected clients interactively.
A **skill** gives the agent written instructions. An **MCP entry** connects it to Ting's tools.
This command sets up both for Codex.

```sh
ccting install --target codex --mode both
```

Use `--mode skill` or `--mode mcp` to install one part. Separate multiple targets with commas.
`--no-place` keeps the executable where it is. By default the installer uses a Homebrew binary
in place and copies other builds to `~/.local/bin` when the destination is available.
With no target or mode specified, `ccting install -y` configures both for every detected client.

| Client | Target | Skill | MCP configuration |
|---|---|---|---|
| Claude Code | `claude` | `~/.claude/skills/ccting/SKILL.md` | `~/.claude.json` |
| Codex | `codex` | `~/.agents/skills/ccting/SKILL.md` | `~/.codex/config.toml` |
| Grok Build | `grok` | `~/.grok/skills/ccting/SKILL.md` | `grok mcp add` (user scope) |

Ting detects Grok Build by its `~/.grok` folder or the `grok` executable on PATH.
With only the folder, Ting can install the skill and reports that it skipped MCP.
For MCP, Ting checks `grok mcp list` before running `grok mcp add ccting -- <binary> serve --mcp`.
Uninstall uses `grok mcp remove ccting` for the recorded entry. Grok manages its own configuration.

For Claude Code, `--location local` puts the skill in the project's `.claude/skills/ccting/SKILL.md`
and the MCP entry in `.mcp.json`. Ting records what it installs and preserves entries it did not create.

On macOS and Linux, Claude Code and Codex connect over HTTP on `127.0.0.1`. Installing an HTTP entry
also registers a per-user login service with launchd or systemd. `ccting daemon` shows the server's
address. Grok Build and clients on Windows use `ccting serve --mcp`, which relays messages over standard
input and output to the same local server.

### MCP tools

The server name is `ccting`. Every tool call takes `projectPath`, the absolute root of the working copy.
Launch the session in that repository. By default, the server lists `explore` and accepts calls to all
registered tools. To list and allow a specific set, start the client with
`CCTING_MCP_TOOLS=explore,callers,impact,refactor_candidates`.

| Task | Tool names |
|---|---|
| Find and read code | `explore`, `search`, `node`, `files`, `grep`, `status` |
| Trace dependencies | `callers`, `callees`, `impact`, `blast`, `orphans`, `suspects` |
| Review structure | `refactor_candidates` |
| Prepare and check edits | `symbol`, `symbols_in`, `references`, `reachable`, `orphaned_by`, `module_path`, `imports`, `inline_check`, `parse_check`, `changed` |

The command-line equivalent of `search` is `ccting query`. For a single MCP operation from a shell,
use `botlink`. It prints one JSON value. These examples use the current directory as the project root.

```sh
ccting botlink ping
ccting botlink list
ccting botlink call explore --projectPath "$PWD" --query "How does the installer select clients?"
```

For structured arguments, pass a JSON object to `ccting botlink call` with `--args`.
Use `ccting botlink rpc` to read a JSON-RPC request from standard input.
See the [agent guide](AI_START_HERE.md) for tool arguments, search scope and index freshness.

## How the index works

A background process called the **builder** discovers files, parses definitions and resolves references to other symbols.
It stores the graph in a local SQLite database, normally `.ccting/ccting.db`, with search data beside it.
The index directory includes its own `.gitignore`. A background watcher updates open projects as files change.

- `ccting sync` picks up changes. `ccting index` rebuilds the whole index.
- `ccting checkpoint` compares the index with the working tree. It exits with 0 when current and 3
  when behind. Use `ccting checkpoint --fresh` to sync before checking.
- `ccting unlock` removes a stale index lock left behind by a stopped process.

When file watching is off, for example with `CCTING_NO_WATCH=1`, `init` can offer to add sync commands
to Git's `post-commit`, `post-merge` and `post-checkout` hooks. `ccting init -y .` accepts that offer.
If the first build finds no symbols, `init` can offer to include ignored nested repositories.
The `-y` option leaves those repositories out.

### Git worktrees

Each working copy has its own index. Ting can start a new worktree's index from an indexed sibling
and bring it up to date. A sparse checkout can use another working copy as its **base**. In that case,
Ting combines the folder's changes with the base index when answering a query.

| Command | Action |
|---|---|
| `ccting project list` | List registered projects. |
| `ccting project seed <path>` | Start a worktree index from a sibling. |
| `ccting project register <folder> --base <base>` | Register the folder over another working copy. |
| `ccting project pin <path>` | Keep an idle project open. |
| `ccting project unpin <path>` | Allow the server to close it when idle. |
| `ccting project remove <path>` | Remove the registration and keep the files. |

### Local state and removal

The server keeps its logs, build queue, project records and HTTP port in `~/.local/state/ccting`.
The local `savings.jsonl` log records estimates of how much source an answer replaces.
Run `ccting stats` for estimated tokens saved per repository and in total over the past seven days.
Use `ccting stats --since 24h --json` for the last day in JSON. Hiding per-answer estimates leaves the report available.
An absolute `XDG_STATE_HOME` changes the parent directory. An absolute `CCTING_STATE_DIR` selects
the state directory directly. See [Security](SECURITY.md) for details on local data and reporting issues.

1. To delete a project's index, run `ccting uninit .` in that project.
2. If you use the shared server on demand, `ccting daemon --stop` stops it for all clients.
3. If you ran `ccting install`, use `ccting uninstall` to remove the items it recorded, including any login service.
   This leaves project indexes and server state in place.
4. Remove the package with `brew uninstall ccting`, `sh install.sh --uninstall` or
   `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall`, matching your installation method.

## Further reading

- [Agent guide](AI_START_HERE.md) · [Source map](docs/README.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)
- Ting is [MIT licensed](LICENSE). [NOTICE](NOTICE) lists third-party licenses, including the [parsing kernel](docs/KERNEL.md).
