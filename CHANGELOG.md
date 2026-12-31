# Changelog

All notable changes to Ting (`ccting`) are recorded here, newest first.

## 1.2.0 (2026-12-31)

- Child worktrees whose parent branch is configured (`branch.<child>.ccvcslibparent`) build on one shared
  graph of the parent's commit, and each keeps its own index of its own changes.
- Release downloads cover macOS on arm64 only, Linux on x86_64 and arm64, and Windows on x64 and arm64.
- Cold builds run faster by keeping extraction and resolution in memory when each fits its memory budget.
- Jobs a caller needs run ahead of queued background work. Running jobs finish first.
- On macOS and Linux, Ting raises its open-file limit at startup to reduce “too many open files” errors.
- `status` checks for changes after Git HEAD moves. If another process holds the writer lock, `sync`
  reports its PID and lock mode instead of saying no files changed.

## 1.1.4

- `status` answers within about two seconds, overlays included, and names what it could not read in time
  instead of waiting on the builder.
- Opening one project no longer blocks other sessions while it opens.
- A folder that returns to its base branch reads the base index again.
- Tool faults are recorded in `faults.jsonl` in the state folder.
- A server that finds its port held retries before giving up.
- `ccting changed` accepts absolute paths inside the selected project.

## 1.1.3

- Fixed waits that could leave overlay commands stuck without a build job. A layer waits for its base
  instead of failing or starting a duplicate build.
- `status` can read an overlay from disk when its builder is idle.

## 1.1.2

- Each repository builds base indexes and overlays separately. Up to three cold builds can run at once.
- JSON commands report a queued or running first build and exit 75 so scripts can retry.

## 1.1.1

- Overlay updates now scale with the number of changed files.

## 1.1.0

- CLI commands use registered overlays. Ting rebuilds older indexes on open, rebuilding only the layer
  for an overlay.

## 1.0.2

- MCP clients start the shared server on demand. Install no longer registers a login service.

## 1.0.1

- `ccting tests` lists indexed tests. Use `--level` with `tests` or `affected` to select a declared level.

## 1.0.0 (2026-12-12)

### What changed

- **`install.sh` fetches minisign when none is installed.** It downloads minisign 0.12 from its release page, checks
  the download against a pinned SHA-256, and uses it for this run only. If that fails it stops, as before, and says
  how to install minisign.
- **The macOS Gatekeeper check in `install.sh` passes.** It now uses `spctl --assess --type open`; the old
  `--type execute` check failed every Mac install.
- **Release archives carry `NOTICE`.** `LICENSE` is the plain MIT License, and the third-party notices (the parsing
  kernel, the vendored grammars, Moot's Kits) moved to `NOTICE`, shipped beside it in every `.tar.gz` and `.zip`.
- **Releases carry SLSA provenance,** `ccting.intoto.jsonl`, covering every archive in `checksums.txt`.
- **Dependencies:** serde_json 1.0.157 and pin-project-lite 0.2.19 clear RUSTSEC-2026-0649, -0650 and -0659;
  [`SECURITY.md`](SECURITY.md) says why the four remaining advisories stay. The Code Chi VCS library (ccvcslib) is
  at 1.0.0. The unused `semver` dependency is gone.

## 0.2.0 (2026-12-10)

Ting now runs under its own name. It no longer presents itself as CodeGraph to agents or on disk.

### What changed

- **The index folder is `.ccting/`.** The project config is `ccting.json` and the ignore file is `.cctingignore`.
- **Environment variables are `CCTING_*`.** Every `CODEGRAPH_*` variable is now `CCTING_*` with the same suffix and
  meaning (`CCTING_STATE_DIR`, `CCTING_MCP_TOOLS`, `CCTING_NO_DAEMON`, `CCTING_DIR` and the rest). The old names
  are not read.
- **The MCP server is named `ccting`,** and `ccting install` registers it as `ccting`.
- **MCP tool names drop the `codegraph_` prefix:** `explore`, `search`, `callers`, `callees`, `impact`, `node`,
  `files`, `status`, `grep`, `blast`, `orphans`, `suspects`, `symbol`, `symbols_in`, `references`, `reachable`,
  `orphaned_by`, `module_path`, `imports`, `inline_check`, `parse_check`, `changed`. A client sees them as
  `mcp__ccting__explore` and so on.
- **Messages say Ting,** including the error for a project that is not initialized.
- **The files are named `ccting`.** The index file is `ccting.db` (in `.ccting/`), its search files are
  `ccting-search.db`, and the server's state folder is `~/.local/state/ccting`.
- **`--help`:** of the six commands 0.1.0 left without it, `suspects` now answers `-h, --help`; `grep`, `blast`,
  `orphans`, `daemon` and `botlink` did not yet support it in this release.

### Upgrading from 0.1

A `.codegraph/` index made by 0.1 is not read; 0.2 builds `.ccting/` fresh. Remove the old folder by hand if you no
longer use CodeGraph.

## 0.1.0 (2026-12-10)

The first release, as `ccting`: builds for macOS and Linux (`.tar.gz`) and Windows (`.zip`), with `checksums.txt`
signed with minisign, the curl and Windows installers, and the Homebrew formula `codedaptive/codechi/ccting`.
Checked against CodeGraph answer for answer ([`docs/SCORECARD.md`](https://github.com/codedaptive/ting/blob/d42683bd/docs/SCORECARD.md)). The original
index path below applies only to 0.1.0.

### What is in the source

- **One binary, one name.** `make bin-release` builds `ccting`, with no link and no second name.
- **Index commands:** `init`, `index`, `sync`, `status`, `checkpoint` (with `--fresh`), `unlock`, `uninit`.
- **Question commands:** `explore`, `context`, `query`, `node`, `callers`, `callees`, `impact`, `implementations`,
  `affected`, `files`, `cycles`.
- **Change commands:** `grep`, `blast`, `orphans`, `suspects`.
- **Server commands:** `serve --mcp` (with `--focus` and `-p, --path`), `daemon` (with `--stop`), `project`
  (`list`, `pin`, `unpin`, `remove`), `botlink` (`ping`, `list`, `call`, `rpc`).
- **Answers for editing tools (Code Chi Xiu):** `symbol`, `symbols-in`, `parse-check`, `changed`, `references`,
  `reachable`, `orphaned-by`, `module-path`, `imports`, `inline-check`, each a command and a `codegraph_` MCP tool.
- **Hook commands:** `worktree-hook` and `prompt-hook`, for Claude Code.
- **Setup commands:** `install` places the built binary at `~/.local/bin/ccting` without root, with no link, and wires Claude, Codex or Cursor (skill file, MCP entry or both); `uninstall` removes exactly
  what install recorded. `--version` prints the version and the build's commit.
- **MCP tools,** under CodeGraph's names: `codegraph_explore`, `codegraph_search`, `codegraph_callers`,
  `codegraph_callees`, `codegraph_impact`, `codegraph_node`, `codegraph_status`, `codegraph_files`,
  `codegraph_grep`, `codegraph_blast`, `codegraph_orphans`, `codegraph_suspects`. `codegraph_explore` is the one
  listed by default; `CODEGRAPH_MCP_TOOLS` lists others.
- **The index:** `.codegraph/tessera.db` in each project, in Ting's own format, built on Moot's PersistenceKit
  over SQLite. It does not read or write CodeGraph's index.
- **Worktree indexes:** a git worktree with no index gets one copied from an indexed worktree of the same
  repository on its first call.
- **One server per machine,** on a local Unix socket and MCP over HTTP on `127.0.0.1`, with a separate builder process that builds and syncs
  indexes for the server and watches the files of open projects.
- **The parsing kernel:** CodeGraph's `codegraph-kernel/`, used unchanged under its MIT license, with vendored
  grammars for the languages it lacks.

### Not built yet

- `--help` on `grep`, `blast`, `orphans`, `suspects`, `daemon` and `botlink`.

### Known gaps

- CodeGraph's web UI, `telemetry` and `upgrade` are left out by design.
