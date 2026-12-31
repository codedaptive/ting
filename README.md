<img src="docs/assets/ting-hero.png" alt="Code Chi Ting. Trace calls. See the impact." width="100%">

<div align="center">

# Code Chi Ting

### Callers, callees, impact and a symbol's source, in one call.

[code-chi.ai/ting](https://code-chi.ai/ting) · [First run](#first-run) · [What it touches](#what-it-needs-and-what-it-touches) · [Get it](#get-it) · [For agents](#for-agents) · [Commands](#commands) · [Contribute](#contribute)

[![release](https://img.shields.io/github/v/release/codedaptive/ting?label=release&color=success)](https://github.com/codedaptive/ting/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

</div>

Coding agents spend much of their effort finding their way around code: searching text, opening file after file,
and guessing at what calls what. Code Chi Ting indexes a project's symbols by name, with the calls, imports and
inheritance between them, and keeps that index current as the code changes. Ask it what calls a function, what the
function calls, what a change to it would reach, or for a symbol's source. Or give `explore` a few names or a
question: it answers in one call with the source of the matching symbols, what depends on them and, when the names
you gave form a call chain of three or more, the call path between them. It matches names and indexed code words, not meaning.

## First run

Run `ccting --version` to see your version and build commit; the
[releases page](https://github.com/codedaptive/ting/releases) lists each release and its downloads.
You can use the CLI without setting up an agent.

With Homebrew on macOS or Linux (the other installers are under [Get it](#get-it)), on a copy of
[sharkdp/fd](https://github.com/sharkdp/fd) at v10.5.2:

```bash
brew install codedaptive/codechi/ccting
git clone --depth 1 --branch v10.5.2 https://github.com/sharkdp/fd && cd fd
ccting init -y .                                          # build the index into .ccting/
ccting status                                            # check the index
ccting explore "run build_patterns build_regex_matcher"   # how does run reach build_regex_matcher?
```

`init` starts the local server on demand and builds the first index. `-y` accepts the defaults,
including git hooks where live watching is off (see [The index](#the-index)). Omit it to choose.
Use `ccting sync` for later edits and `ccting index` for a rebuild. You do not need both `init` and `index`.

The `explore` answer starts with the call path among the three symbols:

```text
**Flow (call path among the symbols you queried)**

1. run (src/main.rs:83)
   ↓ calls [name only]
2. build_patterns (src/patterns.rs:73)
   ↓ calls
3. build_regex_matcher (src/patterns.rs:145)
```

`[name only]` marks an edge bound by name alone, so check it before you rely on it (`ccting suspects` lists such
edges). The answer goes on with what depends on these symbols and their line-numbered source.

**Reading `status`.** An index marked complete can still be resolving references: `ccting status --json` can show
`index.state: "complete"` while `completeness.complete` is `false`, with `incomplete-index` and a `pendingRefs`
count. Judge readiness by `completeness`. Readiness is not freshness: `ccting checkpoint` says whether the index
matches your files. `status` reports what it could read in two seconds by default; if `notReadInTime` appears in
JSON, do not treat missing counts as zero.

To remove Ting again, see [Remove it](#remove-it).

**Measure it on your own repository:** give your agent [the test recipe](https://code-chi.ai/try). It works in a scratch clone, never pushes, and reports measured bytes and time against the plain tools.

## What it needs and what it touches

- **Platforms:** macOS | Linux | Windows. The release workflow builds downloads for macOS (arm64 only), Linux
  (x86_64 and arm64) and Windows (x64 and arm64); there is no Intel Mac download. The assets on the
  [release page](https://github.com/codedaptive/ting/releases) are what each release holds.
- **Tools it requires.** At run time, `git` for a project in a git repository, and nothing else: no Node, no other
  runtime. On macOS it also runs the system's `ps`, `/usr/bin/vm_stat` and `/bin/cp`. The curl installer verifies
  signatures with `minisign` (see [curl](#curl-macos-and-linux)). A build from source needs a stable Rust toolchain, a C compiler, `git` and network access.
- **Files and folders it writes.**
  - `<project>/.ccting/`: the index (`ccting.db` and its search databases) and a `.gitignore` that keeps the folder
    out of git.
  - The server's state folder, `~/.local/state/ccting` (`$XDG_STATE_HOME/ccting` when that is set, or the absolute
    path in `CCTING_STATE_DIR`). When that folder's path is too long for a Unix socket, the socket goes in the
    system temp folder as `ccting-server-<hash>.sock`.
  - Git hooks, only where live file watching is off (`CCTING_NO_WATCH=1`, or WSL with the project on a `/mnt/`
    Windows drive): `ccting init` then offers to add a sync block to `post-commit`, `post-merge` and
    `post-checkout`, and `init -y` adds it without asking.
  - `ccting install`, only when you run it: `~/.local/bin/ccting` (not for a binary under `/opt/homebrew`, `/usr/local` or `/home/linuxbrew/.linuxbrew`), a skill file and an
    MCP entry for each agent harness you pick (listed under [Wire it into your agents](#wire-it-into-your-agents)).
  - The installers: Homebrew's own prefix; the curl installer `~/.ccting/bin/ccting` and a link in `~/.local/bin`;
    the Windows installer `%LOCALAPPDATA%\ccting\bin` and your user `PATH`.
- **Network use.** The server uses an owner-only local socket or Windows pipe and serves MCP
  over HTTP on `127.0.0.1` at the port in `<state>/http-port`. It refuses a request whose `Host` or
  `Origin` names another host. Ting's HTTP client connects only to loopback. Ting has no telemetry, and the git
  commands it runs read the local repository. The installers download from GitHub.
- **Local records it keeps,** in the state folder by default: the server's `server.pid`, `server.log` (which includes a `call-wait` line for each call
  that waits for a queued HEAD sync or whose HEAD check misses its time bound) and `http-port`; the
  index builder's `builder.pid`, `builder.log` and build queue (`ccting-builder-queue.db`); the projects the server
  knows (`projects/`); a record of each daily maintenance window (`maintenance.jsonl`); token estimates (`savings.jsonl`), tool faults (`faults.jsonl`) and install's record of what
  it placed (`install.json`), which `ccting uninstall` reads. The details are in [`SECURITY.md`](SECURITY.md).

## Get it

**Signed releases.** Codedaptive signs Ting's macOS binaries with Apple Developer ID and its Windows binaries
with Microsoft Authenticode. Apple also notarizes the macOS binaries. On macOS, Windows and Linux, you can
verify the Minisign signature on `checksums.txt` with [Codedaptive's public key](distribution/minisign.pub),
then compare your download's SHA-256 hash with the signed list.

### Homebrew (macOS and Linux)

```bash
brew install codedaptive/codechi/ccting
```

Homebrew checks the download against the SHA-256 the formula pins.

### curl (macOS and Linux)

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh | sh
```

The script picks the build for your OS and architecture, checks its SHA-256 sum and the minisign signature on
`checksums.txt`, and on macOS checks the Developer ID signature. It installs to
`~/.ccting/bin` and links `ccting` into `~/.local/bin`, prints the installed version, and tells you how to put
`~/.local/bin` on your `PATH` if it is not there.

If `minisign` is missing, `install.sh` tries to fetch a temporary copy of minisign 0.12 and checks its
SHA-256 against a value in the script. The script never skips verification. It stops on an Intel Mac, for which
there is no release build.

| Variable | Effect |
|---|---|
| `CCTING_VERSION` | Release tag to install, from the releases page (default: the latest release) |
| `CCTING_INSTALL_DIR` | Where the binary goes (default `~/.ccting/bin`) |
| `CCTING_BIN_DIR` | Where the link goes (default `~/.local/bin`) |

Run the same command again to upgrade.

### Windows

Download the script, read it, then run it; do not pipe it into the shell. `-ExecutionPolicy Bypass` applies to this
one run only.

```powershell
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/ting/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

It verifies `checksums.txt` and its signature, installs into `%LOCALAPPDATA%\ccting\bin` and adds that folder to your
user `PATH`. Open a new terminal and run `ccting --version`. If `minisign` is missing, `install.ps1` tries
winget, then a temporary copy verified by SHA-256. Use `-Version` to select a release tag.

Or take the Windows zip (x64 or arm64) by hand from the
[releases page](https://github.com/codedaptive/ting/releases). It holds `ccting.exe`; check it as below and put it
on your `PATH`.

### Check a download by hand

Download the archive for your platform from the [releases page](https://github.com/codedaptive/ting/releases)
(`.tar.gz` for macOS and Linux, `.zip` for Windows), with `checksums.txt` and its minisign signature
`checksums.txt.minisig`. In the folder you downloaded them to:

```bash
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
shasum -a 256 -c checksums.txt --ignore-missing   # Linux: sha256sum -c checksums.txt --ignore-missing
```

The key is also in [`distribution/minisign.pub`](distribution/minisign.pub).

### Remove it

In each project, `ccting uninit -f .` deletes its `.ccting/` folder. Stop the shared server with
`ccting daemon --stop` when no other sessions need it. If you ran `ccting install`, run `ccting uninstall`
before removing the package. It removes what it recorded, including any login service from an older install.

| Installer | Removal command |
|---|---|
| Homebrew | `brew uninstall ccting` |
| curl | `curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh \| sh -s -- --uninstall` |
| Windows script | `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall` |

Last, delete the server's state folder (`~/.local/state/ccting`, or the one `CCTING_STATE_DIR` names) by hand.

## More questions

In any git repository you have checked out:

```bash
ccting init -y .              # build the index into .ccting/
ccting status                 # index state and counts
ccting query <word>           # symbols whose names match
ccting node <function>        # one symbol's source, with what calls it
ccting callers <function>     # callers, up to 20 per definition by default
ccting callees <function>     # what it calls
ccting impact <function>      # what changing it would reach
ccting affected <file>        # the test files that reach a changed file
ccting explore <names or a question>   # the matching symbols' source and what depends on them
```

On the same fd v10.5.2 index as the [first run](#first-run):

```text
$ ccting callers build_regex_matcher
Callers of "build_regex_matcher" (1):

function build_regex_matcher (rust) — src/patterns.rs:145
function    build_patterns
  src/patterns.rs:99
```

Text answers from the index end with `Index:` for each layer, newest layer first. JSON uses `indexState`. Before it, a `callers`, `impact`,
`orphans` or `affected` answer, and a `references`, `reachable` or `orphaned-by` answer, says `Complete.` or
`May be missing edges:` with each reason and its count, so you know when to check further. One reason is
`files not in the index`: source files Ting tried to index and could not, such as a file that failed to parse, one
over the size limit, or a script in a programming language Ting does not parse. Files that hold no code (README,
LICENSE, `Cargo.toml`, JSON and other data, config and prose files Ting does not parse) and paths the repository
ignores are never counted, and never make an answer incomplete (rule 46 of the
[server spec](docs/SPEC-ting-server.md)).

To give the same answers to an AI agent, see [Wire it into your agents](#wire-it-into-your-agents).

## When it fails

| What you see | Exit | Do this |
|---|---|---|
| `ccting: command not found` | 127, from your shell | Put `~/.local/bin` (curl), `%LOCALAPPDATA%\ccting\bin` (Windows) or your build's `target/release/` on your `PATH`, and open a new terminal |
| `✗ Ting not initialized in <folder>` | 1 | `ccting init -y .` in the project, or pass `-p <project>` |
| `Refusing to initialize in / — it looks like the filesystem root.` (or your home folder) | 1 | Run `init` inside one project; `--force` if you mean it |
| `error: unknown command '<word>'` or `error: missing required argument '<name>'` | 1 | `ccting --help`, or `ccting help <command>` |
| `ccting checkpoint` prints `fresh=no` | 3 | The index is behind your files: `ccting sync`, or `ccting checkpoint --fresh` |
| `ccting cycles` lists groups of files | 1 | That is its answer: those files import each other in a circle |

`ccting status` in a folder with no index says `Not initialized` and `Run "ccting init" to initialize`, and exits 0.
If indexing reports a lock left by a process that died, `ccting unlock` removes it.

## Contribute

A fresh clone builds with plain cargo. You need a stable Rust toolchain, a C compiler (the vendored grammars are
C), `git` and network access: cargo fetches Moot's PersistenceKit, QueueKit and CorpusKit and `ccvcslib` from their
public GitHub repositories by tag.

```bash
git clone https://github.com/codedaptive/ting
cd ting
cargo build --release --locked -p ccting --bin ccting    # the binary is target/release/ccting
cargo test --locked -p name-segments                     # one crate's tests
```

Every crate is a folder under `crates/` with its own tests; `cargo test -p <crate>` runs them.

To send a change: open an issue saying what you saw, then a pull request with the tests that prove the fix.
[`CONTRIBUTING.md`](CONTRIBUTING.md) says where a fix belongs, how the code is written and the `make` targets the
maintainers use. Wrong answers are the most useful report: the command, what Ting said, what you expected, and the
smallest code that shows it.

## Who it is for

- **Coding agents.** An agent that speaks MCP connects to the one server, over HTTP or through the stdio relay
  (see [MCP](#mcp)), and asks `explore` (`mcp__ccting__explore`) for the source of the symbols a task touches and
  the call path among them when three or more form a call chain. An agent that cannot hold an MCP
  connection runs `ccting botlink`, one process per question.
- **People working beside agents.** Every answer is also a command: `ccting callers`, `ccting impact`,
  `ccting affected` and the rest print the same facts in a terminal or as JSON for a script.
- **Teams that run many working copies of one repository.** A git worktree with no index gets one copied from an
  indexed worktree of the same repository on its first call, so each agent's checkout answers for its own files.

## What it is not

- **Not a writer.** Ting reads and reports. It never changes your code and never commits, stages, checks out or
  moves a ref. Inside a project it writes only its own `.ccting/` folder, with three exceptions you choose:
  `ccting init` can add a sync block to the repository's git hooks (see [The index](#the-index)), its offer to index
  nested repositories your `.gitignore` excludes adds them to the project's `ccting.json` when you accept, and
  `ccting install --location local` writes Claude Code's skill file and MCP entry into the project.
- **Not a compiler, linter or test runner.** It reports structure. Whether the code is correct is still the job
  of your compiler, tests and linter.
- **Not semantic search.** `explore` and `query` match names and indexed code words, not meaning.
- **Not a hosted service.** Everything runs on your machine. The server listens on a local socket or Windows pipe and, for MCP over HTTP, on
  `127.0.0.1` only, never on another interface. Neither has access control beyond the repository a session was
  launched in ([`SECURITY.md`](SECURITY.md)).
- **Not all of CodeGraph.** Ting has no web UI, and no `telemetry` or `upgrade` command.

Calls across files are resolved by name where nothing better is known, so an ambiguous call can be bound to the
wrong definition. `ccting suspects` lists the edges bound that way.

## Wire it into your agents

`ccting install` sets Ting up for your user, without root: it writes a skill file, an MCP entry or both for the
agent harnesses it finds (Claude Code, Codex, Grok Build). A binary under `/opt/homebrew` or `/usr/local` (Homebrew on macOS) or
`/home/linuxbrew/.linuxbrew` (Homebrew on Linux) stays where it is. One anywhere else is copied to `~/.local/bin/ccting`, unless a file install did not place is
already there, such as the curl installer's link; then install uses the binary where it is and says so.
`--no-place` always leaves it. The full contract is
[`docs/SPEC-install-2026-11-18.md`](docs/SPEC-install-2026-11-18.md).

```bash
ccting install -y   # -y takes every default; from a build: target/release/ccting install -y
```

`ccting install --help` lists the options. `ccting uninstall` removes exactly what install placed, and nothing else;
it asks nothing.

What install writes for each harness (the entries are under [MCP](#mcp)):

| Harness | Skill file | MCP entry | Entry form |
|---|---|---|---|
| Claude Code | `~/.claude/skills/ccting/SKILL.md` (`--location local`: the project's `.claude/skills/ccting/SKILL.md`) | `~/.claude.json` (`--location local`: the project's `.mcp.json`) | stdio relay |
| Codex | `~/.agents/skills/ccting/SKILL.md` | `~/.codex/config.toml` | stdio relay |
| Grok Build | `~/.grok/skills/ccting/SKILL.md` | User entry via the `grok` CLI | stdio relay |

Without a terminal, specify `--target` or `-y`. Otherwise Ting selects no harnesses.
For MCP alone, for example, run `ccting install --target claude,codex --mode mcp`.
Grok Build needs `grok` on `PATH` for MCP. If it is missing, Ting skips that step and tells you.

Install registers no login service. The first command or stdio session starts Ting on demand.

Install never overwrites what it did not write. Ting's MCP entry is named `ccting`; a `codegraph` entry belongs to
CodeGraph, and install leaves it alone. It records each thing it placed
in its state folder, `~/.local/state/ccting` (`$XDG_STATE_HOME` is followed when set), and `uninstall` removes what that record names. It never touches a
project's index or the server's state.

The program is `ccting`, its one name, and Ting writes `ccting` in every command line it prints or installs.

## Languages

The index recognises TypeScript, JavaScript, TSX, JSX, ArkTS, Python, Go, Rust, Java, C, C++, C#, Razor, PHP,
Ruby, Swift, Kotlin, Dart, Svelte, Vue, Astro, Liquid, Pascal, Scala, Lua, Luau, Objective-C, R, Solidity, Nix,
YAML, Twig, XML, `.properties` files, CFML (with CFScript and CFQuery), COBOL, VB.NET, Erlang and Terraform. The
list is in `crates/shared/src/language.rs`.

## For agents

An AI reading this repository starts at [`AI_START_HERE.md`](AI_START_HERE.md), then [`llms.txt`](llms.txt).

### MCP

**One shared server by default.** The first command or `ccting serve --mcp` session starts it. Each
`CCTING_STATE_DIR` runs its own server, and only one server may write a given project's index (the writer lock).
It exits after 24 hours without activity when no clients are connected and no jobs are queued or running. The server binds the port in
`<state>/http-port` before opening its socket. If another process holds that port, a second server exits.
A client that cannot reach the socket uses HTTP when supported or tells you why it started nothing.

`ccting install --target <client> --mode mcp` sets up the stdio relay on all three platforms.
Restart the client and look for `explore`. These examples show the relay entries:

**Codex** (`~/.codex/config.toml`):

```toml
[mcp_servers.ccting]
command = "<path to ccting>"
args = ["serve", "--mcp"]
```

**Claude Code** (`~/.claude.json`, or the project's `.mcp.json` with `--location local`):

```json
{
  "mcpServers": {
    "ccting": {
      "command": "<path to ccting>",
      "args": ["serve", "--mcp"]
    }
  }
}
```

**Direct HTTP** requires a running server. Use `http://127.0.0.1:<port>/mcp` with the port in `<state>/http-port`.
The server reads `Ccting-Launch-Dir` (the folder the session was launched in), `Ccting-Tools` (the tools to list)
and an optional `Ccting-Focus: <dir>,<dir>`. `Ccting-Session` supplies the session key for token estimates.

The tools are `explore`, `search`, `callers`, `callees`, `impact`, `node`, `status`, `files`, `grep`, `blast`,
`orphans` and `suspects`, and the [answers for editing tools](#answers-for-editing-tools); a client shows them as
`mcp__ccting__explore` and so on.

- **One tool is listed by default.** `tools/list` shows `explore` alone; the others can be called but
  are not listed. Set `CCTING_MCP_TOOLS` to a comma list (`explore,callers,impact`) to list and allow exactly
  those.
- **Every call needs `projectPath`,** the root of the code to query. A call without it is answered
  `missing argument: root path to the code you wish to query`.
- **A session answers for one repository:** the one it was launched in, and that repository's git worktrees. A
  path outside them gets guidance, not results. `-p, --path <path>` on `serve --mcp` sets the launch directory.
- **Focus** (`--focus <dir>` on `serve --mcp`, repeatable; over HTTP the `Ccting-Focus` header) narrows `search`
  and `explore` to those directories; pass `scope: "repo"` on a call to search the whole repository. `callers`, `blast` and
  `impact` always cover the whole repository and list results outside the focus separately.
- **`fresh: true`** on any tool waits, within a bound, until the index matches the working tree before answering.
- **`CCTING_NO_DAEMON` changes nothing.** A session or command that finds it set writes one line on stderr saying it
  is ignored (the prompt hook and botlink write none), and still goes through the one server.

### botLink

For an agent that cannot hold an MCP connection, `ccting botlink` runs one MCP operation per process against the
server on this machine and prints exactly one JSON value:

```bash
ccting botlink ping
ccting botlink list
ccting botlink call explore '{"projectPath":"/path/to/project","query":"greet"}'
ccting botlink rpc '<json-rpc frame>'
```

`call` takes its arguments as `--<key> <value>` pairs, as one JSON object, or with `--args '<json object>'`. `rpc`
reads its frame from stdin when none is given. `--socket <path>` or `--http [<url>]` selects a local endpoint.
An explicit socket or URL must already be serving. Exit codes: 0 for a result, 2 when the tool answered with an error, 1 for a transport or
server failure, 64 for bad arguments. A link named `ccting-botLink` to the binary runs `botlink` directly.

### Hooks for Claude Code

Claude Code can run two hooks: a `PreToolUse` worktree hook for the
`mcp__ccting__*` tools, and `ccting prompt-hook`, a `UserPromptSubmit` hook that adds code context to prompts about
code structure. `ccting install` does not set up hooks.

## Commands

`ccting --help` lists public commands. `ccting <command> --help` lists each command's options, including how to
select a project and get JSON.

### Build and maintain the index

| Command | What it does |
|---|---|
| `ccting init [path]` | Create `.ccting/` and build the first index |
| `ccting index [path]` | Rebuild from scratch (only the layer on an overlay) |
| `ccting sync [path]` | Bring the index up to date with the files changed since the last index |
| `ccting status [path]` | Index state and available counts |
| `ccting checkpoint [path]` | The git state the index reflects (HEAD, a hash of uncommitted changes, files pending). Exit 0 when fresh, 3 when not. `--fresh` requests a sync first. By default it reports after at most 30 seconds, then waits up to 10 minutes for a running sync to finish. |
| `ccting unlock [path]` | Remove a stale lock file that is blocking indexing |
| `ccting uninit [path]` | Delete the project's `.ccting/` folder |

### Ask about the code

| Command | What it answers |
|---|---|
| `ccting explore <query...>` | The source of the matching symbols, what depends on them and, when three or more of the names form a call chain, the path among them, in one answer. Takes a question or a list of names. |
| `ccting context <task...>` | Context for a task: relevant symbols, relationships and code |
| `ccting query <search>` | Symbols by name |
| `ccting node [name]` | One symbol's source with its callers and callees, or a file with line numbers and what depends on it |
| `ccting callers <symbol>` | What calls it (20 per definition by default) |
| `ccting callees <symbol>` | What it calls |
| `ccting impact <symbol>` | What is affected by changing it |
| `ccting implementations <symbol>` | The types that implement or extend a trait, interface or class |
| `ccting tests` | List indexed tests, their declared levels and how Ting found them |
| `ccting affected [files...]` | The test files that changed files reach |
| `ccting files` | The project's files, from the index |
| `ccting cycles [path]` | Circular imports between files. Exits 1 when there are any |

A test file can declare `codechi:test <level>` in a comment before its first line of code.
Use one word with lowercase letters, digits or hyphens. Without a declaration, Ting checks the path.
Tests found by path have no level, so a level filter leaves them out.

### Ask about a change

| Command | What it answers |
|---|---|
| `ccting grep <pattern>` | Text matches in every indexed file, grouped under the symbol that encloses each and ranked by incoming edges |
| `ccting blast` | The symbols and files that depend on the lines changed since a base ref, grouped by directory |
| `ccting orphans` | The symbols added since the merge base of a base ref and HEAD with no callers found (needs a base ref) |
| `ccting suspects` | List call edges the resolver bound by name only (std-collision (Rust and Swift), missing-import, several-definitions, low-confidence). Edge confidence is a ranking of how the edge was bound, not a probability. |

### Answers for editing tools

These answer what Code Chi Xiu, the editing tool, needs before it changes code; an agent can use them directly too.
Each takes `-p, --path <path>` and `--json`; the JSON is the contract (`docs/SPEC-ting-server.md`,
"Answers for Xiu"), and the text form prints the same facts as lines. A symbol is an id,
`<path>::<qualified name>` as answers give it (`src/app.rs::Server::start`), or a name; a name that matches several
symbols answers with the candidates. Every file an answer names carries the SHA-256 of its bytes on disk, and
`stale: true` when the index is behind the disk. Each is also an MCP tool, the command with `_` for
`-` (`symbols_in`).

| Command | What it answers |
|---|---|
| `ccting symbol <symbol>` | One symbol's source, with its lines, byte range and kind |
| `ccting symbols-in <file>` | Every symbol in a file, with its lines |
| `ccting parse-check <file>` | Whether the content on stdin parses as that file's language, with each error's line and column. Writes nothing |
| `ccting changed <paths...>` | Request a re-read now. Lists accepted and refused paths. Check `staleFiles` for unfinished reads |
| `ccting references <symbol>` | Every place the symbol is named (definition, use, import or test name), each marked verified or matched by name only |
| `ccting reachable <symbol>` | What reaches the symbol (calls, references, tests), and whether a caller is outside the repository |
| `ccting orphaned-by <symbols...>` | Which further symbols nothing would reach once these are deleted |
| `ccting module-path <file> <language>` | How other files name that file's items (`crate::a::b` in Rust, `pkg.mod` in Python) |
| `ccting imports <file>` | Each import in the file: its line, text, the names it brings in and where from |
| `ccting inline-check <symbol>` | Whether a function can be inlined: its one-statement body and parameters, or the reason not, with its call sites |

`module-path`, `imports` and `inline-check` answer for Rust and Python; for any other language they say it is not
supported yet.

### The server and the rest

| Command | What it does |
|---|---|
| `ccting daemon` | Show the running server: pid, version, uptime, socket, HTTP port and state folder. `--stop` stops it. Also `ccting daemons` |
| `ccting project list` | List registered projects |
| `ccting project seed <path>` | Copy an index from the nearest indexed sibling worktree. Exit 3 if none has one |
| `ccting project register <folder> --base <base>` | Register over a working copy without pinning. By default a layer replaces the folder's index |
| `ccting project pin <path>` | Keep an idle project open |
| `ccting project unpin <path>` | Allow idle release again |
| `ccting project remove <path>` | Unregister without deleting files |
| `ccting stats` | Sum recorded token savings estimates |
| `ccting version` | Print the version. Also `-V`, `--version` |
| `ccting help [command]` | Help |

`ccting stats` estimates reading avoided, not billed tokens. Ting records estimates even when it hides
them. Set `CCTING_TOKENS_SAVED=1` to show them on `query`, `callers`, `node` and `explore`.

The global options `--color` and `--no-color` force or disable ANSI colours; `NO_COLOR` is honoured.

## The index

- **Where.** `<project>/.ccting/`. The main file is `ccting.db`, with its search files beside it. The folder
  carries its own `.gitignore`, so git leaves it out. Storage is built on Moot's PersistenceKit, over SQLite.
- **Beside CodeGraph.** Ting's index format is its own, and Ting never reads, writes or removes CodeGraph's
  `.codegraph/` folder, so both tools can index the same project.
- **Staying current.** While the server has a project open, a background builder watches its files and syncs
  the index as they change. From the command line, `ccting sync` brings it up to date, and
  `ccting checkpoint --fresh` syncs and then reports.
- **What `init` asks, and what `-y` answers.** `init` asks at most two questions, and `-y` (`--yes`) answers
  both without a prompt:
  - **Git hooks.** Only where live file watching is off (`CCTING_NO_WATCH=1` is set, or WSL with the project on a
    `/mnt/` Windows drive) and the project is in a git repository without them: `init` offers to add a sync block
    to the repository's `post-commit`, `post-merge` and `post-checkout` hooks, so the index refreshes after a
    commit, pull or checkout. `-y` adds them. Existing hook content is kept, and a hook that is not a shell script
    is left alone. Where live watching runs, the default on macOS and Linux, there is no question and no hook.
  - **Nested repositories your `.gitignore` excludes.** Only when the first build found no symbols and the
    project holds such repositories: `init` offers to add them to the project's `ccting.json` and index them.
    `-y` declines, and prints the `includeIgnored` line to add by hand.

  `-y` changes nothing else: `init` refuses a home folder or the filesystem root with or without it (`--force`
  allows them).
- **Worktrees.** A git worktree with no index gets one on its first call: copied from an indexed worktree of the
  same repository, or built in the background when there is none.
- **Shared parent graph.** Two child worktrees whose branches each name the same parent
  (`branch.<child>.ccvcslibparent`) pin one copy of the parent's graph, and each keeps its own local generations.
  This is for children configured that way, not for every worktree.
- **Overlays.** `ccting project register <folder> --base <base>` drops the folder's full index, not its
  source files. Ting builds a layer for differences from the base index. Check `ccting status --json <folder>`
  for `layerBuild`: `queued`, `running`, `failed` or `built`. `init` and `index` build only the layer here.
- **While building.** A JSON command that gets a first-build notice exits 75. Retry later.
  `indexBuild` is `building` or `queued`. For queued builds, `queuePlace` counts jobs waiting ahead, not
  the running job. Jobs a caller needs run before background work. `status` and `project list` do not change priority.
- **Status.** Reading status does not rebuild an older index. For readiness and `notReadInTime`, see
  [First run](#first-run).
- **Server state.** The server keeps its lock, socket, logs and build queue in `~/.local/state/ccting`
  (`$XDG_STATE_HOME/ccting` when that is set to an absolute path), or in the absolute path `CCTING_STATE_DIR`
  names.

## Ting and CodeGraph

Ting began as a Rust rewrite of CodeGraph and answers the same questions through the same MCP tools and CLI
commands. **Ting uses its own names:** the program is `ccting`, its MCP server
registers as `ccting` (tools `mcp__ccting__*`), the index is `.ccting/ccting.db`, the project settings file is
`ccting.json`, the server's state is in `~/.local/state/ccting`, `ccting install` writes its skill as
`skills/ccting/SKILL.md`, its environment variables are `CCTING_*`, and its messages name Ting. The one exception is
the parsing kernel under `kernel/`, used as CodeGraph wrote it, which reads two `CODEGRAPH_*` variables
([`SECURITY.md`](SECURITY.md)). It adds:

| Addition | What it is |
|---|---|
| `grep` | Text search grouped by enclosing symbol |
| `blast` | What depends on the lines changed since a base ref |
| `orphans` | Symbols added since a base ref with no callers found |
| `suspects` | Call edges bound by name only |
| `--fresh` | `checkpoint --fresh` on the command line and `fresh: true` on the tools: sync first, then answer |
| Worktree indexes | A copy from an indexed sibling when available, or a layer over a registered base |
| botLink | One MCP operation per process, for agents that cannot hold a connection |

It leaves out CodeGraph's UI, installer, upgrade and telemetry.

The parsing kernel under `kernel/` is CodeGraph's `codegraph-kernel/`, under its MIT license, taken unchanged from
Codedaptive's fork of CodeGraph ([codedaptive/codegraph](https://github.com/codedaptive/codegraph)) at the commit
[`docs/KERNEL.md`](docs/KERNEL.md) records. A parser fix goes to that fork, and Ting moves its pin.

## How it fits Code Chi

[Code Chi](https://code-chi.ai) is a family of small tools for people and coding agents, each with one job, built
to be used together. Xiu needs Ting, and Dan needs Wuji.

| Tool | Program | What it does |
|---|---|---|
| **Code Chi Ting** | `ccting` | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Skips tests that already passed on the same inputs, with a receipt for each run |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | `ccxiu` | Edits code across files, checked before it writes |
| [Code Chi Dan](https://github.com/codedaptive/dan) | codeteam2 (ccdan is coming) | Runs a standing team of agents |
| [`ccvcslib`](https://github.com/codedaptive/ccvcslib) | a library | The git library |

Works with [MOOT](https://github.com/codedaptive/mootx01-ce).

The `ccting` program calls none of the other tools. It reads version control only through `ccvcslib`.

## Where to go next

- **The documents:** [`docs/README.md`](docs/README.md).
- **Changes:** [`CHANGELOG.md`](CHANGELOG.md).

## Security

Ting runs locally and reads the code you point it at. What it reads, writes and runs, and how to report a
problem, are in [`SECURITY.md`](SECURITY.md).

## License

Ting is licensed under the MIT License, the same license as upstream CodeGraph. The third-party code in this
repository keeps its own licenses: the parsing kernel is MIT, Copyright (c) 2026 Colby Mchenry, and the vendored
grammars under `kernel/grammars/` and `kernel-grammars/grammars/` carry their own `LICENSE` files.
[`NOTICE`](NOTICE) lists each one.
