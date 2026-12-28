# Parity harness

The harness for the parity checks Done 1-4, 6, 7, 9, 11 and 13-16. For Done 1-3 it compares the core answers (where a name
is defined, what calls it, what it calls, what a change reaches) of the TypeScript fork and Tessera as (symbol, file,
line) entries, over the same queries and the same scripted-edit scenarios. The corpus query run supports Tessera
through `TESSERA_BIN`; unsupported queries are explicitly skipped, never counted equal.

## The one command

From the repo root (each Rust step runs through `bin/make-step.sh <check-id>`: it reads the step's test from `jin.toml`
and runs `make zone-test-one` on that test file, GROUP=integration, fresh run, no wait limit, CARGO_TARGET_DIR unset,
leaving a make test record; the checks, level harness, are in `jin.toml`):

    FORK_SOURCE=<a clone of the fork> CORPUS_SOURCE=<a local clone of codedaptive/mootx01-ce> crates/tessera/tests/parity/bin/run-harness.sh

It builds the fork if needed, clones the pinned corpus, indexes it, answers every query, runs every scenario,
and writes the goldens to `crates/tessera/tests/parity/golden/fork/`. About 8 minutes on an M-series Mac once the fork is built;
the first run also builds the fork (npm and the native kernel, about 4 minutes).

Needs: git, Node 20 or later with npm, a Rust toolchain (the fork's kernel), `lsof`. Disk: PARITY_WORK holds the
built fork (~1 GB), a corpus cache (~0.2 GB), and the run's temporary clones/indexes (~0.6 GB while running).
PARITY_WORK defaults to `target/parity-work` under the repo root (harness.conf). FORK_SOURCE and CORPUS_SOURCE have no default: set both in the environment; bin/prepare-fork.sh and bin/prepare-corpus.sh stop with a usage error (exit 2) naming the one that is missing.

The large corpus is used only by `large:` lineage shapes; `bin/prepare-corpus.sh large` caches it in
`PARITY_WORK/corpus-large` at `LARGE_CORPUS_COMMIT`, cloned from `LARGE_CORPUS_SOURCE` (a local clone; no default)
or `LARGE_CORPUS_URL` (empty by default). With neither set it exits 2; a source that lacks the commit, with no URL,
exits 1. Its clones, the cache and each run's own, are made with `--no-hardlinks`. `LARGE_NARROW` (default
`packages/kits/GeniusLocusKit`) is the folder a sparse shape checks out and `LARGE_WIDE` (default `packages/kits`) the
one its sparse-set case adds. The commit, URL and two folders are set in harness.conf.

Other forms:

    TESSERA_BIN=<repo>/target/release/ccting crates/tessera/tests/parity/bin/run-harness.sh tessera --only-queries
    PARITY_BURNDOWN=/path/burndown.md TESSERA_BIN=<repo>/target/release/ccting crates/tessera/tests/parity/bin/run-harness.sh tessera   # a counted run: release binary only
    crates/tessera/tests/parity/bin/run-harness.sh --out DIR       # write the answer set elsewhere
    crates/tessera/tests/parity/bin/run-harness.sh --only-queries  # skip the scenarios
    crates/tessera/tests/parity/bin/run-harness.sh <side> --only-scenarios --out DIR  # the scenarios alone (--out is required)
    crates/tessera/tests/parity/bin/run-harness.sh tessera --lineage <corpus>:<shape>[,...] --out DIR  # the lineage scenario alone
    crates/tessera/tests/parity/bin/run-harness.sh fork --mcp     # write the fork's MCP answer set, without scenarios
    crates/tessera/tests/parity/bin/compare.sh [LEFT] [RIGHT]     # default: golden/fork-mcp against PARITY_WORK/answers/tessera
    TESSERA_BIN=<release ccting> crates/tessera/tests/parity/bin/scorecard-harness.sh [--out FILE]   # the scorecard run, see "Tests"

`--lineage <corpus>:<shape>[,...]` runs only the lineage scenario on those shapes (it needs `--out`); every other
scenario is listed in `skipped.tsv` as `not run (--lineage)`, and no queries run. `<corpus>` is `moot`, `ting` or
`large`, `<shape>` a row of `scenarios/lineage/shapes.tsv`. `PARITY_LINEAGE` takes the same list
(`large:<layout>-<n>` included); the default is every shape on `moot` and `ting`.

## Tessera corpus run and reports

For every verb except `db-name` and `index-folder` (the tool's index folder in a repo: fork `.codegraph`, Tessera `.ccting`), `TESSERA_BIN` must name an executable regular file; an unset, missing or
non-executable binary produces `tessera: not built`, exit 3. `TESSERA_COMMIT` identifies the binary in its version line and reports; without it,
the version uses the first 12 hex digits of its SHA-256 and reports use `unknown`.

A counted run (`PARITY_BURNDOWN` set) needs a release `TESSERA_BIN`: `make bin-release` builds it as
`<repo>/target/release/ccting` (`$CARGO_TARGET_DIR/release/ccting` when `CARGO_TARGET_DIR` is set). `run-harness.sh tessera` and `compare.sh` refuse any other binary with one line on stderr and exit 3,
before any run folder or comparison. A release build is recognised by its symbols: the workspace's `[profile.release]` sets
`strip = "symbols"`, so the check wants `nm -U` to read the binary and list no symbol with a lowercase type letter (a
local symbol); a binary that lists one is refused as a debug build. The check holds for a copy of the binary. The driver of a
counted run exports `PARITY_BURNDOWN` for `run-harness.sh` as well as for `compare.sh`. The fork side is never gated.

Each served query (status, files, search, callers, callees, impact, node, explore, grep, blast, orphans,
suspects) goes
through `TESSERA_BIN botlink call <tool> '<json>'` (`<tool>` is the bare MCP tool name; the fork's is `codegraph_<tool>`), launched from the corpus clone with that clone as `projectPath`;
a `--fresh` row is sent as `fresh: true`. The adapter unwraps MCP text, without hiding differences from the fork's
MCP output. The `-j` rows of search, callers, impact, files and status instead run Tessera's CLI (`query`,
`callers`, `impact`, `files`, `status`) with the row's flags, and every checkpoint row runs its `checkpoint`
command (its `--fresh` asks the server to sync, SPEC-ting-server rule 40); grep's `--json` row and the status text row stay MCP. The five
CLI-only rows (cli-explore, context, affected, implementations, cycles) are routed to Tessera's CLI command of the
same name (cli-explore to `explore`). The list is `cli_only.tsv` (row tool, Tessera CLI command), read by both
`tool/tessera_args.mjs` (the routing) and the comparer (`cli_only_tools.rs`). All five are served. CLI output
and exit code pass through unchanged. Every Ting launch runs with HOME set to the sandbox home and XDG_CONFIG_HOME to its `.config`, and without
`CODETEAM_SESSION` and `CCTING_TOKENS_SAVED` (either would turn the tokens-saved line on); each Ting run's home holds
`.config/ccting/config.toml` with `savings_line = false` (`ccting_config`, `bin/ccting_config.sh`; server spec rules
27 and 30), so no answer carries the line. The index step runs `init -y .` alone, like the fork's, and does not start the daemon or the builder: the first
served call after it does. `PARITY_READY_TIMEOUT_S` defaults to 1200 seconds, allowing a cold build rather than
imposing a fixed wait, and bounds `init`. Every other Tessera call has a separate `PARITY_CALL_TIMEOUT_S` hang guard
(default 120 seconds). Tessera's
index answer is `init`'s output, kept at `raw/index/build.txt` like the fork's; its `index/build` row is compared,
not skipped; `init` prints the fork's phase lines, so the row is equal when the indexed file, node and edge counts are; from 0.2.0 Ting prints `Initializing Ting` there, and no known-differences row covers that line yet.

A query the adapter skips (exit 4) leaves no answer file. `<out>/skipped.tsv` starts with
`# tool<TAB>query<TAB>reason` and records unsupported tools (`not served: <tool>`).
`--only-queries` also lists every omitted scenario as `not run (--only-queries)`. A run with no skips removes an
old skip list. The comparer reads both sets' skip lists: a listed missing answer is SKIPPED, and a key either
list names that neither set answers is also SKIPPED once, with the left reason taking precedence. Thus
rows skipped by both remain visible in the report and tally. Answers present on both sides still compare even if
listed. With the default left set, `bin/compare.sh` also sets `PARITY_LEFT_CLI` to `golden/fork`: a row Tessera
answers and the left set does not, that `golden/fork` has, is compared with the fork's CLI answer (CLI to CLI) when
it is a row the left set skips or a row of a CLI-only tool (`cli_only.tsv`). Any other missing left answer stays a
difference, so MCP rows are compared MCP to MCP.
`--only-queries` runs no scenarios; Tessera's run takes them too, so neither side needs it.

`unresolved` tags identify fewer non-blank result lines supported by Tessera's status evidence: unresolved references for
callers/callees/impact, or unresolved references/no search sidecar for search. A tag labels the mismatch; it
excuses nothing. A difference is judged only in a core answer (node except `*-lines`, search, callers, callees,
impact, blast). There it passes when the entries are the same in other wording, when a known-differences row covers
it, or when it is better: a fact in `correct/<language>.tsv` (`correct/corpus.tsv` for the corpus) for that answer
that Tessera's answer shows and the fork's does not. Two answers with no entries pass only when both runs exited 0
and both said there are none: a blank answer, an empty JSON answer, the tool's own no-results line (such as
`No results found for "x"`), or a sectioned callers answer whose every section reads `- (no callers)` or
`- (no callers found in the index)`. Any other answer with no entries fails, whether the harness cannot read it or its run
failed. Any other difference, explore and context included, is reported, never failed.

Set `PARITY_REPORT=/path/report.md` for a dated Markdown report with the Tessera and corpus commits, per-tool
tallies (with `better` and `reported` columns), a `## CLI to CLI (N)` list of the keys compared that way (their
difference headings end `(cli)`), the sections `## Judged differences`, `## Better` and `## Reported, not judged`,
and the skipped list. Set `PARITY_BURNDOWN=/path/burndown.md` to append one dated row
`matched M/T | judged J | reported R | <seven tools d/c> | unresolved k` over every Done-1 row (matched counts equal,
known, better and reported; a skipped row counts as unmatched, and scenarios are excluded); the seven tools are
status, files, search, callers, callees, impact and node, in that order. Rows go under the current table's header; when the
file's last table has an older header or none, it is kept as it is and a new header starts a new table. Explore and
grep counts appear in `matched M/T` and in the report's per-tool table, not as columns of the row.
`bin/compare.sh` exports these settings, `TESSERA_COMMIT`, and harness.conf's `CORPUS_COMMIT` to the Rust step;
artifacts are written even when differences fail the comparison. In the report's per-tool tallies, skipped answers
stay outside the denominator.

The language run's Tessera side (`bin/lang-harness.sh tessera`) is described under "Language samples".

## Resource ownership and cleanup

Each harness/scenario/language run exclusively creates its root before creating disposable resources. An existing
root is refused, even with a `.parity-run` marker. Links (including dangling links and linked ancestors) do not grant
ownership. On a collision, archive the prior run's artifact folder yourself or choose a new `PARITY_WORK`; the harness
never reclaims it automatically. Reusable `fork`, `corpus` and language-sample caches are not cleanup targets.

An exit trap handles success, early failure, HUP, INT and TERM. It proves the root's device/inode identity, then asks
the adapter to stop. Only after confirmed stop does cleanup copy the state's direct `*.log` files (including rotated
`*.log.*` files) into the retained `<run>/tool-logs/<basename>` artifacts. This includes the fork's `builder.log` and
`server.log`, on both success and index failure. Each named clone/index (every disposable resource but state and home:
repo and wt, or x, y and z) that holds `<index folder>/errors.log` (`.ccting` for Tessera, `.codegraph` for the fork) has it copied to `<run>/tool-logs/<name>-errors.log`;
one holding both gets `<name>-ccting-errors.log` and `<name>-codegraph-errors.log`; both the fork and Tessera write there the files an index run could not parse. A state log with the same name as such
a copy fails cleanup explicitly. No state, home or named clone/index is removed until every log source and archive has
been read completely and revalidated against its identity and SHA-256 proof. Sources are copied, never moved early: a
failure on the last archive must not consume the first source.

When there are logs to archive, from state or any resource, cleanup creates the archive folder exclusively; an existing
folder, even empty, is refused. Linked sources, destinations or ancestors, hard-linked/nonregular logs, changed
boundaries and existing artifacts fail cleanup explicitly. Root identity and the link-free identities of the archive
folder and of every folder a source sits in (state, each resource and its index folders) are rechecked at archive
boundaries. Files are opened without following links, and destination files are created exclusively, never overwritten.
An archive failure makes the run fail and keeps all source logs, state, home and repos. New partial artifacts may remain
for inspection; cleanup never deletes them to roll back over a possibly replaced or unowned path. A run that failed
before any tool wrote a log has nothing to archive, and no `tool-logs` folder is created.

After archive proof, cleanup removes only that owner's named clones/indexes, state and sandbox home. This includes
builder-queue's x/y/z and worktree-copy's repo/wt. Raw/normalised answers, transcripts, archived logs and substitutions
remain. Reusable caches are untouched. The parent never sweeps scenario folders: a child whose stop or archive failed
keeps its resources even if the parent stops safely. A scenario failure or an unproven language stop makes the overall
harness fail.

The fork stop validates readable, single-link regular JSON PID files, then checks each live process's birth stamp,
entry/role and inherited isolated state/home. Two observations must agree, and evidence retained across a retry
rejects identity changes. Real launches (`codegraph.js serve --mcp` and the forked
`dist/extensions/host/builder/main.js`) and tiny regression stand-ins have distinct exact command checks.
It stops the server before the builder to prevent restarts, polls after TERM for a 750 ms window, and escalates only
the same owned identity to KILL with another 750 ms window. Identity checks can extend those windows; each `ps` child
is capped at 2 s to tolerate shared-host latency. Timeouts and nonempty unmatched rows share one fresh attempt.
Only an owned target's observation after an actual TERM/KILL attempt may follow a final unmatched-row failure with
one native signal-0 probe: only its typed ESRCH independently proves absence, never the malformed row. Both roles,
retries, pre-signal checks and this proof share a 20 s stop budget, checked before and after that probe.
It does not call the potentially hanging `daemon --stop`. Missing records or dead PIDs need no signal; positively
unrelated processes are left alone. Malformed, linked or unreadable records, unknown or inconsistent identities,
a timeout after the retry, exhausted budget or unproven exit fails explicitly and retains affected resources.
On Darwin, whitespace in inspected process paths is ambiguous in `ps` output and is refused rather than guessed.
Cleanup helpers require Node; they use the run's isolated state, not the host server state.

## Pins (harness.conf)

- Fork: `FORK_SOURCE` (set in the environment; no default) at `FORK_COMMIT` = `4fdda779`, cloned into `PARITY_WORK/fork` and built there.
- Corpus: `codedaptive/mootx01-ce` at `4e076e80da2779acfb84086b17f6173b0df5568e` (2,852 indexed files, Swift and
  Rust), cloned from `CORPUS_SOURCE` (a local clone; set in the environment, no default) or, when it lacks the commit, `CORPUS_URL`.
- Ting corpus: `codedaptive/ting` at `TING_CORPUS_COMMIT` = `ce4a3827f00527dcd2215fd7a6792690b519944c`, cloned into
  `PARITY_WORK/corpus-ting` from `TING_CORPUS_SOURCE` (a local clone; set in the environment, no default) or, when it
  lacks the commit, `TING_CORPUS_URL`; `bin/prepare-corpus.sh ting` makes it (`bin/prepare-corpus.sh` alone, or with
  `moot`, makes the mootx01-ce corpus).
- Upstream: `UPSTREAM_VERSION` (1.6.7) and `UPSTREAM_COMMIT` (1dd70eb2f998..., the v1.6.7 tag's commit and npm's gitHead): upstream colbymchenry/codegraph, installed by `bin/prepare-upstream.sh` from npm, install scripts off, its npm cache in `PARITY_WORK`, into `PARITY_WORK/upstream`.

## Layout

| Path | What |
|---|---|
| `bin/run-harness.sh` | the one command; exits 1 when the normalise step printed no `parity: normalised` line |
| `bin/compare.sh` | the comparer on two answer sets (with the default left set, also the fork's CLI goldens for CLI-only rows); prints the step's output after it ends and exits 1 when the `parity: ` summary line is missing; the step also fails when both answer sets are empty |
| `bin/judge-scenarios.sh` | the scenario judge on two scenario folders; exits 1 when the step printed no `scenarios: ` line; the step also fails when the golden folder has no `.txt` scenario |
| `bin/scorecard-harness.sh` | the scorecard run: both tools on every labelled example, scored once, written as the SCORECARD text |
| `bin/done-4.sh` | Done 4, the cold index: four cold `init -y .` runs of the pinned corpus, each on its own copy of one clone, interleaved fork, tessera, tessera, fork, each with a fresh HOME and state dir and the same sandbox environment on both sides (telemetry, Do Not Track and the update check off; on the fork these are its one non-default, and Tessera reads none of them; Tessera's runs also get XDG_CONFIG_HOME under their HOME, whose config turns its tokens-saved line off, and no `CODETEAM_SESSION`; the `#` lines of `runs.tsv` name the settings and which are the fork's non-default); records wall, user and sys CPU, peak memory, load before and after, exit, and files, nodes and edges in `PARITY_WORK/done-4/runs.tsv` (the fork's CPU and peak are `/usr/bin/time -l` of its init tree; Tessera's CPU is the client's plus the live server's and builder's, read with `proc_pid_rusage` by `bin/tessera_rusage.py`, and its peak is the largest lifetime footprint of the three; when a process cannot be read, the 14th field of the run's record says `not measured: <why>` (else `-`), never a zero; the `#` lines name the method); macOS only (NOT RUN elsewhere); Rust step `tessera-parity-done-4` |
| `bin/done-6.sh [--drive-only] [--work DIR]` | Done 6, the overlay index: sets a worktree's parent branch (`git config branch.work.ccvcslibParent main`), has the server build its overlay, compares its answers with a fresh full index, lands it and reads the base's fold; reads the base's file stamps right after init and judges that the overlay build restamps none; judges that the overlay's layers are its own generation over a graph of the base commit, that the graph is kept once in DIR/state and that the worktree's `.ccting` holds no copy of it or of the base; every ccting call runs with HOME=DIR/home, XDG_CONFIG_HOME=DIR/home/.config and no `CODETEAM_SESSION` or `CCTING_TOKENS_SAVED`, and DIR/home/.config/ccting/config.toml turns the tokens-saved line off (`ccting_config`); ends with a copy-in step (a fresh worktree, no registration) that done-9's trace covers and done-6 does not judge; Rust step `tessera-parity-done-6`. Exits 2 also for a run folder over 82 bytes (its state socket, DIR/state/server.sock, would pass the server's 100-byte limit) |
| `bin/done-7.sh [--drive-only] [--work DIR]` | Done 7, the CLI through the server: runs every ccting command of `done/served/commands.tsv` (a not-run row is skipped) plain (under `env -i` with HOME=DIR/home, XDG_CONFIG_HOME=DIR/home/.config and no `CODETEAM_SESSION` or `CCTING_TOKENS_SAVED`; DIR/home/.config/ccting/config.toml turns the tokens-saved line off) and under `sandbox-exec` with `done/served/deny-ccting.sb`, denying the fixture's `.ccting` by logical and physical path; a `cat` control proves the profile denies; a `builder` or `worker` row also needs the index files to hash the same before and after each side's run, and a `builder` row's ready line must name the pid in `builder.pid`; the Rust step `tessera-parity-done-7` judges each command against server spec rule 39; off macOS every command is NOT RUN with the reason. Exits 0 PASS, 4 FAIL, 6 NOT RUN only, 1 broke, 2 usage, an existing folder, or a run folder over 82 bytes (its state socket, DIR/state/server.sock, would pass the server's 100-byte limit), 3 not a release build |
| `bin/done-9.sh [--work DIR]` | Done 9, one VCS library: scans production code under crates/ for git spawns, git2/gix use, `.git` reads and git-state reads (`.git` pointer content, `commondir`, `HEAD`, `packed-refs`, `refs`); build.rs and its `build/` modules and test code are listed apart. Any git write fails 9b2, ccvcslib's included. It drives done-6.sh with a git shim on PATH to see every git child of ccting; Rust step `tessera-parity-done-9`; `PARITY_DONE_9_SOURCE` (optional) names the tree it scans, by default the judged commit's `crates/`, copied by `bin/judged-tree.sh` from the commit in `$TESSERA_BIN version` (else `TESSERA_BUILD_COMMIT`) and removed after the Rust step; a missing, unknown or absent commit, or a run folder over 76 bytes (the drive's state socket, DIR/drive/state/server.sock, would pass the server's 100-byte limit), is a usage error, exit 2 |
| `bin/done-11.sh [--out FILE]` | Done 11, the Xiu contract: see "Tests"; Rust step `tessera-parity-done-11` |
| `bin/done-13.sh`, `bin/done-14.sh`, `bin/done-15.sh` (each `[--out FILE]`) | Done 13, 14 and 15, server spec rules 45-48, 49-51 and 52-56: see "Tests"; Rust steps `tessera-parity-done-13`, `-14`, `-15` |
| `bin/done-16.sh <answers-dir> [--out FILE]` | Done 16 judges the lineage scenario's answers (`scenarios/lineage.sh` runs it after its shapes; the report goes to `REPORT-done-16.md` beside `<answers-dir>`, or to `--out`). Rule 11: each answer equals the expected view's (scores exactly; hits with equal scores may come in another order, SPEC :137), with the top-level `saved` block left out; when only the search hits' scores or order differ, the FAIL lists each differing hit's raw scores beside whether the hit order matches. Rule 81's form for more than 8 levels; the other rows are under "Done 16 and the lineage depth record"; Ting's own expected differences in `done/lineage/expected-differences.tsv`. Rust step `tessera-parity-done-16`. Exit 0 PASS, 4 FAIL, 6 NOT RUN only, 1 a step broke, 2 usage |
| `bin/make-step.sh <check-id>` | runs one harness check's Rust step: reads the check's test from `jin.toml` and runs `make zone-test-one` on that test file (GROUP=integration, fresh run, no wait limit, CARGO_TARGET_DIR unset), leaving a make test record; exit 2 when `jin.toml` has no such harness check, 1 when make fails; `run-harness.sh`, `compare.sh`, `judge-scenarios.sh`, `lang-harness.sh`, `scorecard-harness.sh` and `rust-step.sh` call it |
| `bin/rust-step.sh <name> <check-id> <log>` | runs a done drive's Rust step through `bin/make-step.sh <check-id>`, prints the step's last `<name>: judged` line (the proof the step ran), and exits 0 when nothing failed, 4 when the summary counts a FAIL, 6 when it counts only NOT RUN, 1 when the step broke or printed no summary, 2 for a usage error; every done-*.sh uses it |
| `bin/judged-tree.sh <dest> <path>...` | copies paths of the judged commit (the parenthesised commit in `$TESSERA_BIN version`, called without `CODETEAM_SESSION` or `CCTING_TOKENS_SAVED`, else `TESSERA_BUILD_COMMIT`) out of git into `<dest>` and prints the commit; exit 2, nothing made, when there is no such commit, a path is absent, or `<dest>` exists |
| `bin/prepare-fork.sh`, `bin/prepare-corpus.sh` | build the fork, cache the corpus (run-harness calls both); prepare-fork.sh appends `[workspace]` to the clone's `codegraph-kernel/Cargo.toml` (restored first in an existing clone), so cargo builds the kernel as its own workspace when PARITY_WORK sits inside another one, such as the default `<checkout>/target/parity-work`; FORK_SOURCE is never written |
| `bin/prepare-upstream.sh` | installs upstream's npm release |
| `bin/lib.sh` | shell helpers shared by bin/ and scenarios/ |
| `bin/own_run.sh`, `bin/owned_paths.mjs`, `bin/safe_path.mjs` | exit ownership, root identity and link-free path checks |
| `bin/archive_tool_logs.mjs` | log-set preparation, exclusive archive ownership and all-files proof before disposal |
| `bin/archive_copy_log.mjs`, `bin/archive_read_log.mjs` | exclusive descriptor copies and stable, regular single-link byte/identity proofs |
| `bin/lang-harness.sh`, `bin/lang-fetch.sh`, `bin/lang-lib.sh` | the language-sample run, its fetch, their helpers; lang-harness.sh exits 1 when the step printed no `lang-samples:` line |
| `samples.tsv`, `lang-symbols.tsv`, `lang-queries.tsv` | the samples, their symbols, their query set (data) |
| `correct/<language>.tsv` | hand-checked correct answers (Swift, Rust, Objective-C) |
| `known-differences.tsv` | the known-differences list the normaliser and comparer read |
| `cli_only.tsv` | the CLI-only rows and their Tessera CLI commands, read by `tool/tessera_args.mjs` and the comparer |
| `golden/lang/` | the fork's CLI language goldens that fit; `outside.tsv` hashes the rest; `outside-mcp.tsv` hashes the fork's MCP language sets |
| `tool/tool.sh` | the adapter: one command line over either tool (`fork`, `tessera`); its header lists the verbs |
| `tool/fork.sh`, `tool/tessera.sh`, `tool/mcp-call.mjs` | fork CLI/stdio and Tessera botlink and CLI adapters |
| `tool/mcp_args.mjs`, `tool/fork_mcp_query.mjs` | neutral query mapping and fork MCP query dispatch |
| `tool/tessera_args.mjs`, `tool/tessera_run.mjs` | Tessera's mapping gates, `-j`, checkpoint and CLI-only (`cli_only.tsv`) CLI routing and bounded calls |
| `tool/stop_owned.mjs`, `tool/process_identity.mjs`, `tool/process_snapshot.mjs`, `tool/stop_budget.mjs` | observed fork termination, process ownership and shared stop budget |
| `tool/many_sessions.mjs` | runs N concurrent sessions on one side (Ting `botlink call --http` to one server; fork and upstream kept-alive `serve --mcp` launchers), times each session's cold index from the run start (upstream including `--init`) and records the sampler's readings |
| `tool/rss_sample.mjs` | samples a side's processes and resident memory with ps (node, client, server, builder by process group), peak and settled |
| `queries.tsv` | the query set (data) |
| `scenarios/*.sh` | the scripted-edit scenarios |
| `scenarios/lineage.sh` with `scenarios/lineage/` (`shapes.tsv`, `run-shape.sh`, `cases.sh`) | Ting's lineage stack. Each shape is a chain of `git worktree add` levels of one clone, each attached to its parent (by `project register --base`, or by `git config branch.<branch>.ccvcslibParent` when register answers that the chain comes from version control), plain or sparse, at 3, 4, 8 and 9 levels, on the Moot and Ting corpora. The cases on the deepest folder (edit, untracked, missed-watch and commit-head; sparse shapes add sparse-set) are each asked at once and again after a fresh call. Each answer is compared with one plain index of the same files, made sparse for a sparse shape. A 9-level shape asks only the guidance probe. The fork prints `scenario not run` |
| `done/lineage/` | Done 16's judge, and `expected-differences.tsv`, Ting's own expected differences |
| `golden/fork/` | the fork's CLI goldens: `<tool>/<id>.txt`, `index/build.txt`, `scenarios/<name>.txt` |
| `golden/fork-mcp/` | the fork's MCP query answers and skip list |
| `fork_mcp/` | fork MCP mapping, skipping and harness tests |
| `main.rs` and the other `.rs` files | the normaliser and the comparer, with their tests |
| `cleanup/` | sandbox harness regressions, real local process fixtures and bounded inspection evidence |

When available in the validation suite's resolve tests, the ignored framework-detection tests read `$PARITY_WORK/corpus` (default
`target/parity-work/corpus` under the repo root), as cached by `bin/prepare-corpus.sh`. Run them with:

    make zone-test-one DIR=crates/tessera/tests/validation CARGO_TEST_ARGS='frameworks_detection -- --include-ignored'

## The query set

`queries.tsv`, one query per line: tool, id, arguments. 63 queries over explore, node, search (the fork's
`query`), callers, callees, impact, files, status, grep, blast, orphans, suspects and checkpoint, with the
`--fresh` and `--checkpoint` variants of explore, node, search, callers, callees and impact, and one row each for
the CLI-only commands cli-explore, context, affected, implementations and cycles, compared CLI to CLI.
cli-explore is the fork CLI's `explore`, named apart so its answer path `cli-explore/<id>` never meets the MCP
explore rows' `explore/<id>`. With `index/build`, Done 1 counts 64 rows. Answers are CLI
stdout for a fork CLI run, or unwrapped MCP text for fork MCP and Tessera runs, then stderr under
`--- stderr ---` when there is any, then `--- exit <code> ---`. Skipped queries have no answer file.
`golden/fork/` has one answer per `queries.tsv` row, plus `index/build.txt` and one answer per scenario;
`golden_fork_rows_tests.rs` checks for missing or unmatched answer paths and duplicate query rows.

## The scenarios

Each runs on its own throwaway corpus clone with its own state dir, through the adapter only, and prints a
transcript: the answers it asked for and yes/no verdicts on what it observed. Both sides run them:
`bin/run-harness.sh tessera` without `--only-queries` runs them for Tessera.

| Scenario | What it checks |
|---|---|
| `sync-after-edits` | an added symbol, a new file and a deleted file appear after `sync`; a later edit is seen by a `--fresh` query |
| `worktree-copy` | a new worktree's first MCP call copies the sibling's index (no cold build), then catches up its own edit; the sibling does not see it |
| `idle-close` | with a 20 s idle timeout an unused database is closed in both the server and the builder, and the server reopens it on the next call |
| `builder-queue` | a sync sent while cold build X runs waits for X and ends before queued cold build Y starts |
| `lineage` | Tessera only: every shape of `scenarios/lineage/shapes.tsv` on both corpora (or the `--lineage` selection), then `bin/done-16.sh` on the answers; the fork prints `scenario not run` |

Verdicts, not raw job lines: when a watcher sync lands is timing, so the transcript states the order facts the
spec fixes (SPEC 9-10) and nothing that moves between runs.

### Done 16 and the lineage depth record

The lineage scenario runs with `CCTING_WATCH=vcs` and records the watch, the branches and each edited file. A level
is ready when `query parityLineage<k> -j` exits 0 and names a node exactly `parityLineage<k>`; exit 75 or an answer
without that name waits, up to `PARITY_LINEAGE_READY_S` seconds (default 900). That query is the first ccting call
on each level. Its evidence is kept in `first-call/`: the first answer (`level-<k>.txt`), `status -j` taken after the
first exit 75 (`level-<k>-status-building.json`), the ready answer (`level-<k>-ready.txt`) and the builder's job
start lines for the level (`level-<k>-builder.txt`). Every probe answer is also in `depth/`.

Done 16 judges, beside the answers:

- first call: the first answer exits 75, a builder job start line exists, a status taken while building exits 75
  and the level becomes ready. A first exit 0 that lacks the symbol (`0 without parityLineage<k>`) fails. A level
  with no status says why (`no building answer before ready`, or the build finished first), which is recorded, not
  failed;
- depth: `status -j` of each level up to 8 reads that level's depth from `indexState`;
- parent link: each level's `ccvcslibParent` names the branch below it (NOT RUN when the levels were attached by
  register);
- ninth level: the index folders and the state dir are unchanged, `builder.log` has no job line for it and no depth
  is claimed;
- answers: each step's `indexState` layers are checked. A differing answer asked at once passes as
  `not reconciled in time` when it lists the edited file as stale. In the guidance probe, `status` and `prompt-hook`
  exit 0, the other CLI commands exit 1, and the two tool calls are judged on their text only. A status answer is
  judged without the parts either side names in `notReadInTime`. When the reference answer carries `notReadInTime`,
  a field the reference left null while Tessera has a value is not judged either. A null on Tessera's side is always
  judged. The verdict names every part it did not judge: `(not judged: <parts>; <owner>)`;
- a run missing its branches or another needed fact fails.

A sparse shape whose level is not ready in time is one NOT READY row and is not rerun.

A shape of 4 or more levels also runs parent-moves: after level min(levels, 8) is ready, a new symbol is committed on
its parent's branch and the level is asked about it. It passes when the level's pins (its own generation, and each
graph's folder and graph) are unchanged, the answer taken after the graph job lacks the new symbol, and `builder.log`
since the commit has exactly one `prepare-graph` job line and no folder job (sync, catch-up, watch-sync, seed,
cold-build, open), except level k-1's own sync or watch-sync (SPEC :744), where level k is the one asked. No
`prepare-graph` job starting after the commit within `PARITY_LINEAGE_START_S` seconds (default 1200), or that job not
ending within `PARITY_LINEAGE_MOVE_S` seconds of its start (default 1200, SPEC :75's deadline counted from the job's
start and :77's 20 minutes for a graph's preparation; both times read from `builder.log`), fails. The fact
`parent_moves_queue` records the seconds from the commit to the job's start; `parent_moves_end` records that job's end
time and status from the copied `builder.log`, or `none` when no end appeared. The evidence is in `parent-moves/`:
`pins-before.txt`, `answer-first.txt`, `pins-after.txt`, `answer.txt` and `builder.log`.

`PARITY_RSS=1` (off by default) samples each level's resident memory into `rss/level-<n>.json` and the fact
`rss_peak_kb_level_<n>`, and the report adds a peak RSS column.

Beside the answer folder, Done 16 writes `REPORT-lineage-plain.md` and `REPORT-lineage-sparse.md`, one for each
layout that ran, with a table per run (branch, parent link, depth, first call), a Parent moves line and a verdict.
The layout's verdict is FAIL or NOT READY if any run is; else INCOMPLETE unless each corpus that ran has its 4, 8 and
9 level shapes (a `large` run also requires those of `moot` and `ting`); else NOT RUN if any run is; else PASS.

A step the side's adapter cannot answer (exit 4) prints `not run: <reason>` in place of its answer, and a verdict
that depends on that step prints `<label>: not run: <reason>`; a scenario whose index is skipped prints
`scenario not run: <reason>` and stops. The step helpers are in `bin/scenario_steps.sh`. On Tessera, `checkpoint`
steps run its CLI `checkpoint` command, and `--fresh` queries and `fresh:true` calls go to MCP with `fresh: true`.
`builder-queue` runs on Tessera with the cold-build hold passed to its builder as
the fork's `CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS`, Tessera's `CCTING_BUILDER_COLD_BUILD_DELAY_MS`; the hold takes effect only where Tessera's builder reads that variable.

`bin/judge-scenarios.sh [LEFT] [RIGHT]` judges the yes/no verdicts of RIGHT's transcripts against LEFT's (defaults
`golden/fork/scenarios` and `$PARITY_WORK/answers/tessera/scenarios`): it prints each scenario's verdict tally
and the verdicts that are different, not run or missing, and fails on any different or missing. The step's output is printed only after the step ends, and a run with no
`scenarios: ` summary line fails with exit 1. It also judges each
`== core <title>` step's entries; a core step with no entries on both sides fails, whatever its text, and a step with
entries on one side only fails as different. Other answer text is reported, not judged: the fork's
transcripts hold CLI output and Tessera's MCP text.

## What is normalised

One normaliser, `normalise_text.rs`, tested in `normalise_text_tests.rs`. Rules, in order:

1. ANSI colour codes and carriage returns are removed.
2. The run's own paths become tokens: `<RUN>` (the run folder, holding the corpus clone `<RUN>/repo` and the
   scenario folders), `<WORK>` (PARITY_WORK), `<FORK>` (the built fork), `<HOME>`; each in its given, physical and
   `/System/Volumes/Data` spelling.
3. ISO-8601 timestamps become `<TIME>`.
4. JSON numbers whose key ends in `Ms`, `Millis`, `Seconds`, `Bytes`, `Pid`/`pid` or `At` become `<N>`.
5. Durations after "in", "took", "waited" or "after" (`55.4s`, `1m 1s`) become `<DUR>`.
6. The database size in `status` (`DB Size:`, `**Database size:**`) becomes `<SIZE>`.
7. Pids in prose (`pid 81234`, `PID=77`) become `<PID>`.
8. Other temp dirs (`/var/folders/...`, `/tmp/...`) become `<TMP>`.
9. Trailing blanks go; the text ends in exactly one newline.

On Tessera's answers only, the known-differences list's `normalise:` rows run right after the run's paths in rule 2, each a replace;
a `<from>` beginning `\<` matches only at a word start, and one beginning `\R` is a regex whose every
match is replaced by the token taken literally ("Known differences"); a `normalise:` row whose `<from>` begins `\X` is refused (that is the expanding regex only `output_text_strips.rs` uses).

On Tessera's side only, after the known-differences mappings, the normaliser removes the output text the server spec adds and the
fork never prints (rules 45, 47, 49 and 53, `output_text_strips.rs`, joined in by
`side_substitutions.rs`). It drops the completeness line; the rule 53 `Stale: <path>` and
`Index: <revision> write <count>` lines at an answer's foot, with the blank lines before them, except a CLI graph
form's blank line after its last entry, which stays (a
`Checkpoint:` footer and a stderr or exit trailer stay after them); an unsettled read's whole answer
(its `May be missing edges` line and its `Index:` lines); and, from the callers, impact and orphans
JSON answers, the top-level `completeness`, `indexState` and `staleFiles` keys. It maps the rule 47
empty wording back to the fork's, and drops the rule 49 marks:
`[name only]` and `[low confidence <n>]` on explore's relationship and flow lines, `[reached only through uncertain
edges]` on impact's entries, and in impact's JSON an entry's `uncertainPath` and a marked edge's `confidence` and
`nameOnly`. Output text is not compared (Done 1), and the fork's goldens are never rewritten.

Ordering is not normalised: the order of results is part of an answer. To check repeatability, use two fresh,
distinct `PARITY_WORK` folders and separate `--out` directories, then compare those answer sets with `diff -r`.
Reusing a retained run root is refused, even after its disposable resources have been removed.

## The golden set

Kept in the repo when the whole set is at most 2 MB and no answer is over 256 KB; past either, it moves out of
the repo with a fetch script. The fork's set is 68 answers, 468 KB on disk, the largest 31 KB, so it lives in
`golden/fork/` and there is no fetch script. (A blast in JSON from the far base alone was 0.6 MB, which is why the
JSON blast query uses the near base.)

The comparison uses the fork's MCP answers against Tessera's MCP answers, except the rows Tessera answers through
its CLI (the `-j` rows of search, callers, impact, files and status, the checkpoint rows, `index/build`, and the
five CLI-only rows), which are compared with `golden/fork` when the MCP set skips the row or the row's
tool is listed in `cli_only.tsv`. The separate set in
`golden/fork-mcp/` contains 50 answers, 332 KB on disk, largest 25,192 bytes, within the same 2 MB / 256 KB rule.
`golden/fork/` contains CLI and scenario answers. The explore queries pin the codex memory file path because the fork
breaks equal-score ties by rowid. Regenerate the MCP set from the repo root with (no `CARGO_TARGET_DIR` export is
needed):

    FORK_SOURCE=<a clone of the fork> PARITY_WORK=<a fresh folder> crates/tessera/tests/parity/bin/run-harness.sh fork --mcp

The harness first indexes through the CLI while no server exists, keeping that answer at `<run>/index-build.txt`,
outside the answer set. It then sends every `queries.tsv` row through `tool/tool.sh fork mcp-query`;
`tool/mcp_args.mjs` maps each row to the fork's MCP arguments. The first call starts the run's own fork server,
which the owned stop stops. No scenarios run. The run folder is `PARITY_WORK/runs/fork-mcp`; use `--out DIR` to
write the answer set elsewhere. Its `skipped.tsv` has 13 rows: index/build, five `-j` rows (`no MCP form: -j`),
three checkpoint rows (`no MCP tool: checkpoint`), and four scenarios. A regeneration would add the five
CLI-only rows as `no MCP tool: <tool>`; the committed list is unchanged.

To check repeatability, choose two fresh, distinct PARITY_WORK folders and two separate output paths. Run
these commands (FORK_SOURCE set in the environment) one after another; a status answer containing `Changes since index: unknown ...` in timeout form
indicates a failed run that must be rerun:

    PARITY_WORK=<work-a> crates/tessera/tests/parity/bin/run-harness.sh fork --mcp --out <out-a>
    PARITY_WORK=<work-b> crates/tessera/tests/parity/bin/run-harness.sh fork --mcp --out <out-b>
    diff -r <out-a> <out-b>
    diff -r <out-a> crates/tessera/tests/parity/golden/fork-mcp

The two fresh runs used for this set had empty diffs against each other and the committed set.

## Known differences

`known-differences.tsv` is the table of differences caused only by the kernel or by a deliberate design decision,
as data; a row may also be a CLI form taking the fork MCP's default (row 34). Each row is
handled one of three ways (`known_difference.rs`):

- `normalise:<from>=><to>`: the normaliser maps Tessera's spelling or count to the fork's in Tessera's answers only
  (`PARITY_SIDE=tessera`), after the run's paths: row 1, the program name in command hints (three lines, `tessera `, `\<ts ` and
  `ccting `, each to `codegraph `; Ting's MCP tools carry no `codegraph_` prefix, and the harness pairs the fork's `codegraph_X` with Ting's `X`). Row 1 maps only
  `tessera` or `ccting` followed by a space, anywhere in the answer, or `ts` followed by a space at a word start (every command
  hint's form); other spellings stay differences until Tessera's real output shows what the row must cover. Row 5,
  the index file name (`ccting.db` to `codegraph.db`; row 36 maps `.ccting/` to `.codegraph/`; row 37 maps Ting's status wording to the fork's, both written from the spec), and row 10, the status Backend line
  (`**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar` to the fork's
  `**Backend:** node:sqlite (Node built-in) — full WAL + FTS5`; two
  more rows with id 10 map the CLI `status` text line `Backend:   PersistenceKit (SQLite) — full WAL + search sidecar`
  to `Backend:   node:sqlite — built-in (full WAL)` and the `status -j` value
  `"backend":"PersistenceKit (SQLite) — full WAL + search sidecar"` to `"backend":"node-sqlite"`),
  row 18, the version in the status `Index built with` and `Running Ting` lines (`v0.2.0 (extraction ` to
  `v1.6.2 (extraction `; the row's `<from>` follows the workspace version, which
  `read_known_differences_tests` checks; Tessera prints the `Running Ting` line with the workspace version and the `Index built with` line with the
  version that stamped the index, the workspace version when this binary built it), rows 25 and 26, the status `-j`
  values `"version":"0.2.0"` and `"builtWithVersion":"0.2.0"` (to `"version":"1.6.2"` and
  `"builtWithVersion":"1.6.2"`; both `<from>` values follow the workspace version, which
  `read_known_differences_tests` checks; they are normalise rows, not an `answers:` row, so the answer's node, edge
  and per-kind counts are still compared; the language samples compare no `status -j` answer today), and row 21 (the Rust sample's, dtolnay/semver 280ebcb6, `**Total edges:**` line, mapped 1060 to the fork's 951: Tessera has 109 edges the fork lacks, from three causes. (a) The kernel pin: 99 `calls` read from the arguments of the 22 expression macros (`assert!`, `assert_ne!`, `assert_eq!` here) and 3 `instantiates`, which are `QuotedChar(*ch)` calls in `write!` arguments that resolution promotes because their target is a struct (crates/resolve/src/driver/promote_edge_kind.rs:57-62). (b) Extract's Tessera-side reader (`append_rust_macro_calls.rs`) adds the 5 calls inside `fuzz_target!` bodies. It skips any call the kernel already holds at the same name, line and column. These 5 are not a kernel-pin difference and are not claimed better. (c) The kernel pin reads 2 function-value references (`map(Prerelease::new)`, `map(BuildMetadata::new)` at fuzz/sort_version.rs:22-23, :29-30 and :36-37). Status counts are not judged for Done (MISSION :99), so the row only maps the total. The kernel-pin edges are a known difference (MISSION :100). If any of the 5 `fuzz_target!` calls ever shows in a core answer (def, callers, callees or reach), it needs a correct-answer check showing it better (MISSION :98), or it is a failure (MISSION :101)), and row 22, the unlinked-callers note Tessera appends after a blank line to a
  `callers` answer with no callers. Row 22 is a `\R` regex mapped to nothing and run on every Tessera answer, any
  tool and any language sample; it drops only a block of the note's shape, which shows in `callers`
  answers (MCP text, and the CLI `callers` text once server's cli-nav prints it) that print
  `No callers found in the index for "X"` or a section's `- (no callers found in the index)` (SPEC-ting-server
  rule 47); the note is dropped before the completeness line is stripped. The shapes are exactly: a singular
  head with one site; or a plural head with 2 to 5 sites, or with 5 sites listed and a `> - … +N more` line (the head counts 6 or more). The
  head's count is not checked against the sites shown. Everything else, and any text after the note, stays a
  difference (Tessera better for every language: callers says how many unlinked references of that name exist and where, instead of a bare `(no callers)`; the language limit on what we fix covers extraction and resolution, not this tool output; the fork prints the bare answer). An answer that differs only there compares equal.
- A `<from>` beginning `\<` maps only at a word start: the start of the text, or after a blank, a backtick, a quote
  or `(`. The `\<` itself is not part of the text matched. Row 1's `\<ts ` therefore maps `ts ` in a command hint and
  never touches a `.ts` file name or a word ending in `ts`.
- A `<from>` beginning `\R` is a regex (the rest of the `<from>`, after `\s` becomes a space): every match is
  replaced by `<to>` taken literally, so a `$1` in `<to>` stays `$1`. A row whose regex does not compile is refused
  with its line number.
- A `<from>` beginning `\X` is refused with its line number: it is the expanding regex only `output_text_strips` uses, not a row form.
- `answers:<tool/query@language>,...`: the comparer (`bin/compare.sh`, and the language judge) reports a
  difference in a matching answer as `KNOWN (#<row> <reason>)`, not as a failure. Row 3 excuses
  `files/queuekit-flat@corpus`, `files/queuekit-grouped@corpus` and `files/queuekit-json@corpus` (kernel-only Swift
  enum cases).
  Rows 27 and 28 excuse `blast/base-json@javascript` and `blast/base-json@typescript`. There the kernel pin's
  `constructor_member` makes a function assigned to a member of a function or class declared in the same scope into a
  method, and the fork 4fdda779 does not list it. On typescript, row 28 also covers the test-d/ group's label and
  seedNames order, where the fork's const-alias pass adds a calls edge Tessera does not make (resolve). Rows 29 and 30 excuse `status/text@yaml` and `status/text@twig`,
  where the kernel pin's `php_directory_include_path` adds 4 import nodes and their contains edges in symfony/demo
  (993 edges to the fork's 989); status is not a core answer, so the rows change its label from REPORTED to KNOWN.
  Rows 31 and 32 excuse `files/dir-flat@yaml` and `files/dir-tree@yaml`, where the same kernel function gives
  config/preload.php 2 symbols to the fork's 1. Row 33 excuses `status/text@razor`, where the kernel pin rewrites a C#
  null-conditional receiver `?.` to `.` in a call's callee name (kernel/src/csharp.rs:1183-1188), so three
  `_countdownTimer?.` calls in Blazored/Toast link to CountdownTimer's Pause, UnPause and Dispose (1188 edges to the
  fork's 1185); the fork 4fdda779 makes that rewrite only for Kotlin and TypeScript/JavaScript receiver chains. Status
  is not a core answer, so the row changes its label from REPORTED to KNOWN. Each of rows 29 to 33 excuses its whole
  answer, so a later difference in it also reads KNOWN until the row is narrowed.
  Row 35 excuses the blast changed-area hub label, `p` in Tessera against `remove_redundant_codex_direct_entry_from`
  in the fork, in blast/base, blast/base-depth1, blast/base-strict and blast/base-markdown at corpus 4e076e80.
  blast/near-base-json has no `p` header and keeps its judged verdict. Both tools rank the hub by the same rule: the area's seeds ordered behavioural first, then by in-degree (incoming edges of every kind, crates/tool-support/src/queries_shared/blast_store.rs:39-40) descending, then by name (crates/tool-blast/src/blast/area_signal.rs:58-63, the label taken at :83). `p` has in-degree 9 in Tessera, its file's contains edge and 8 calls, and 1 in the fork, the contains edge alone; `remove_redundant_codex_direct_entry_from` has 6 on both, so it labels the fork's area and `p` labels Tessera's. The 8 calls are inside the assert!/assert_eq! arguments of codex_memory.rs's own test functions, which the kernel pin reads (kernel/src/rustlang.rs:1063-1081) and the fork's kernel does not: a difference that comes only from the kernel pin, a known difference (MISSION :100).
  The row excuses each whole answer, so a second
  difference in those four answers also reads KNOWN until the row is narrowed.
  No row covers the Rust impact/type-depth1 answer, which row 21's macro-body edges change: its core entries are the
  same on both sides, only impact's section order differs, and that is not an entry, so the judge gives Same.
  The grep and suspects answers are reported, never failed.
  Rows 2, 4, 6, 15, 16, 19, 20 and 34 name known causes and match no answer yet (`answers:-`); a lane fills the
  patterns when Tessera's answers show where they land. Row 34 is the CLI `impact` form, text and `-j` alike, with a
  `--depth` that parses as NaN: Tessera sends no depth, so the `impact` tool walks its default 2
  (crates/cli-nav/src/nav_commands/graph/impact_answer.rs:35-37, crates/tool-nav/src/handlers/impact/look_up_impact.rs:29,
  the fork MCP's default at src/mcp/tools.ts:4288), while the fork 4fdda779's CLI keeps the NaN
  (src/bin/codegraph.ts:2767) and its depth test (src/graph/traversal.ts:651) is never true for NaN, so only its node
  and edge budget (traversal.ts:616-632) caps a walk. No harness query passes a NaN depth.
- `json-key:<key>`: one key, no comma or space. When Tessera's JSON answer has the top-level key `<key>` and the fork's
  has none, and the two answers are equal once `<key>` is set aside (stderr and exit lines included), the comparer
  reports the difference as KNOWN with the row's reason; the rest of the answer is still compared. Row 38 is the one
  row: `json-key:saved`, the top-level `saved` object Ting's JSON answers (CLI `-j` and MCP json) carry (server spec rules
  26 and 30). The code is `split_json_key`, beside `split_known`.

A judged difference that no row covers and no fact shows better is a failure. `bin/compare.sh` compares the mootx01-ce set as language `corpus`
(`PARITY_LANGUAGE` overrides it).

## Language samples

Every language the fork supports is also run on a public sample repo. `samples.tsv` lists
one per language of the fork's `LANGUAGES` (`src/types.ts` at `f2b04c92`, minus `unknown`): 41 rows, each with
repo URL, pinned commit, license, size and why it exercises the language. Every URL, commit and license was read
from GitHub; tsx/jsx share `pmndrs/zustand` and yaml/twig share `symfony/demo`.

### The one command

    LANG_TEST_DIR=<a sample folder> FORK_SOURCE=<a clone of the fork> crates/tessera/tests/parity/bin/lang-harness.sh --fetch

fetches every sample under `LANG_TEST_DIR` (skipping one already at its commit), builds the fork if needed, runs the
query set per language and writes the fork's CLI goldens. The full form is
`bin/lang-harness.sh [fork|tessera] [--mcp] [--fetch] [language...]` (side `fork` by default). Other forms:

    crates/tessera/tests/parity/bin/lang-fetch.sh [language...]                 # fetch only
    crates/tessera/tests/parity/bin/lang-harness.sh [language...]               # fork CLI goldens, without fetching
    crates/tessera/tests/parity/bin/lang-harness.sh fork --mcp [language...]    # the fork's MCP language answer set
    crates/tessera/tests/parity/bin/lang-harness.sh tessera [language...]       # Tessera against the MCP set

`fork --mcp` sends each query through `tool/tool.sh fork mcp-query`, as `run-harness.sh fork --mcp` does, in the
run folder `PARITY_WORK/runs/lang-fork-mcp`. The CLI index answer stays at `<run>/index-build.txt`, outside the
answer set. `lang-harness.sh tessera --mcp` is a usage error (exit 2).

`tessera` runs Tessera through its adapter (`TESSERA_BIN`: MCP through botlink, and Tessera's CLI for the `search`,
`callers`, `impact`, `files` and `status` rows with `-j` and the `checkpoint` rows) in the run folder
`PARITY_WORK/runs/lang-tessera`, with one throwaway state dir per language and the owned stop. Every Tessera
language run is judged and recorded, so `lang-harness.sh tessera` always requires a release `TESSERA_BIN`, recognised
as for a counted corpus run ("Tessera corpus run and reports"): an unset, missing, non-executable or debug binary is
refused with one line on stderr and exit 3 before any run folder is created. The index step's answer (`init -y`)
stays at `<run>/cold-build.txt`, outside the answer set. Each language is compared with its `golden-mcp` golden
(below); a language without one is FAILED (no fork golden).

In every mode a query the adapter skips (exit 4) leaves no answer and is a row of
`<run>/<language>/answers/skipped.tsv` (`# tool<TAB>query<TAB>reason`). The language judge reads both sides' skip
lists as `bin/compare.sh` does: a missing answer either list names is SKIPPED, not a difference.

`LANG_TEST_DIR` (no default: set it in the environment; bin/lang-fetch.sh and bin/lang-harness.sh stop with a usage error, exit 2, when it is not set) holds one
shallow checkout per repo, `<owner>__<repo>`, and the goldens too large for the repo. Only `lang-fetch.sh` creates
it. The samples take about 115 MB there, the outside goldens about 11 MB. With the fork built, the whole run takes
29 to 42 minutes on an M-series Mac (two runs of the fork CLI; under a minute per language: 42 to 45 CLI calls, each
a Node start); temporary clones/indexes under the run folder (`PARITY_WORK/runs/lang-fork`, `lang-fork-mcp` or
`lang-tessera`; about 0.3 GB for the fork CLI run) are removed after
proven stop. Answer artifacts remain, and a later run refuses that existing root rather than replacing it.

### Skipped is not passed

Each language ends PASSED, FAILED or SKIPPED (`judge_lang_run.rs`), and the run ends with
`lang-samples: <p> passed, <f> failed, <s> skipped (<n> languages)`. SKIPPED: `LANG_TEST_DIR` does not exist, or
the sample is not at its commit; nothing was checked, so it never counts as passed. FAILED: the index build
failed; the sample indexes to an empty graph, or its language (`indexed_as` in `lang-symbols.tsv`; cfquery is
carried by cfml files) is not among the indexed languages; a correct answer is not shown or a correct fact is not
checked ("correctness not checked"); or (Tessera's side) a
judged core difference not covered or shown better, or no accepted fork MCP golden. The judge reads the status answer as JSON
(`status/json`, the CLI set) or as MCP text (`status/text`: `**Total nodes:**` and the `**Languages:**` list). The
run exits non-zero when any language failed, and 6 when every language was skipped (none passed or failed), so an
all-skipped run never reads as a pass; a run with some languages passed and the rest skipped exits 0.

### Queries per language

`lang-queries.tsv` is the query set of `queries.tsv` (same tools, same `--fresh`/`--checkpoint` variants; the five
CLI-only rows run on the corpus only; its orphans row reaches Tessera too, over botlink like the corpus's) with the
corpus's symbols replaced by `{TYPE}`, `{FUNC}`, `{FILE}` and `{DIR}`; `lang-symbols.tsv` fills them per language with
symbols chosen from the sample (indexed with the fork, then read in the source). Rows naming one language add its
correct-answer queries. Impact runs at depth 1 and grep inside `{DIR}`, so a small sample's answers do not repeat
the whole sample.

### Language goldens

There are two sets: the fork's CLI set (`lang-harness.sh fork`) and its MCP set (`lang-harness.sh fork --mcp`),
which Tessera's run is compared with. Each set's hash is one sha256 over every answer's path and bytes and its
`skipped.tsv`.

The CLI set: the recorded CLI language goldens were not regenerated for the current fork pin. Per language, `golden/lang/<language>/` holds the set when it is at most 48 KB (`LANG_GOLDEN_MAX_KB`) and no
answer is over 256 KB, which keeps the in-repo total under the 2 MB rule above for all 41 languages (41 x 48 KB).
A larger set is written to `LANG_TEST_DIR/golden/<language>/` and its hash to `golden/lang/outside.tsv`. There is
no remote copy to download: the fork's run is the fetch (run `lang-harness.sh <language>` to rebuild one). The
language judge accepts an outside golden only when its hash matches the recorded one. Every language's CLI set is
over 48 KB (60 to 296 KB, 6.3 MB in all; the JSON impact and callees answers are most of it), so all 41 live outside
and `golden/lang/` holds `outside.tsv`.

The MCP set is recorded at the fork pin in harness.conf (`4fdda779`). Each language's set always goes to
`LANG_TEST_DIR/golden-mcp/<language>/`, never into the repo, with its hash in `golden/lang/outside-mcp.tsv`
(language, sha256, KB). Tessera's run accepts a language's MCP golden only when its hash matches that row.

### Correct answers

Parity alone passes a bug both tools share, so for Swift, Rust and Objective-C (the languages we fix ourselves)
`correct/<language>.tsv` lists facts checked by reading the sample's source: a call that must resolve to a
given definition, a symbol that must exist. Each row names an answer, a key, and `field=value` pairs some
object under that key must carry (`correct_answer.rs`). `check_correct_answers.rs` checks them against any tool's
answer set; the language run does it on every answered set, the fork's included.

Each fact has two rows sharing an id: a JSON row (a `-j` answer) and an `under = mcp-text` row naming the tool's MCP
text answer, whose symbols `mcp_text_entries.rs` reads as `name`, `kind` (when the text shows one), `filePath` and
`line` entries. A fact is checked once, by its first form whose answer the run did not skip
(`split_unchecked_correct.rs`). The fork's MCP set (`fork --mcp`) skips every `-j` answer (no MCP form), so it
checks the MCP-text rows; Tessera answers the `-j` rows of `search`, `callers`, `impact`, `files` and `status`
through its CLI and checks the `search` and `callers` facts through their JSON rows (the other three have no JSON
rows), and checks the `callees` facts through their MCP-text rows; the fork CLI run checks the JSON rows. A fact whose forms
are all skipped prints `NOT CHECKED: <tool/query> skipped (<reason>)`, and the language is FAILED with "correctness
not checked" (`answered_verdict.rs`), never PASSED.

## Tests

    make zone-test-one DIR=crates/tessera/tests/parity

runs the normaliser and comparer tests (the corpus and scenario compares judge only core answers by entries, as
"Tessera corpus run and reports" says; hand-made answer sets: identical, one differing, missing on either side,
extra, both skip lists and keys absent on both sides), the fork MCP mapping, skip and harness tests, the compare
script's default and explicit paths, the known-differences list (rows read, normalised rows compare equal, listed answers reported
as known, others failing),
the language judge and summary (skipped never passed, empty graph failing), the correct-answer checker
(pass, wrong target, missing symbol, MCP-text rows), the MCP text reader (`mcp_text_entries.rs`), the one-form-per-fact
split and the verdict that fails a language with an unchecked fact. Cleanup regressions also run sandboxed harness/scenario/language scripts,
exercise ownership refusal, partial clones, signals and unwind, and verify real local server/builder termination.
The `ps` fixtures cover transient/persistent timeouts, identity changes, atomic reservations and direct free-path
execution without Node startup. These tests need local git, Node and OS process tools, but neither the real fork
nor the network. The ignored tests
`harness_normalise`, `harness_compare`, `harness_scenarios`, `harness_lang`, `harness_score`, `harness_done_4`, `harness_done_6`, `harness_done_7`,
`harness_done_9`, `harness_done_11`, `harness_done_13`, `harness_done_14`, `harness_done_15` and `harness_done_16` are
the harness's steps, each run by its bin script (`run-harness.sh`, `compare.sh`, `judge-scenarios.sh`,
`lang-harness.sh`, `scorecard-harness.sh`, `done-4.sh`, `done-6.sh`, `done-7.sh`, `done-9.sh`, `done-11.sh`,
`done-13.sh`, `done-14.sh`, `done-15.sh`, `done-16.sh`). Each script starts its step by its check id,
`tessera-parity-<step>` (`normalise`, `compare`, `scenarios`, `lang`, `score`, `done-4`, `done-6`, `done-7`, `done-9`,
`done-11`, `done-13`, `done-14`, `done-15`, `done-16`), through `bin/make-step.sh <check-id>`: it reads the check's
test path from `jin.toml` and runs `make zone-test-one` on that test file with `--ignored --exact --nocapture`
(GROUP=integration, fresh run, no wait limit, CARGO_TARGET_DIR unset), so the step leaves a make test record. The
fourteen checks are in `jin.toml` at level `harness` (kind command, fresh, limit 30m). `jin.toml` holds 17 checks:
these fourteen, the validation check below, and the `unit` and `integration` checks of the zone test;
`harness_check_paths_tests.rs` asserts the fifteen `--ignored --exact` paths, the fourteen and the validation test.
The done scripts (done-4, 6, 7, 9, 11, 13, 14, 15 and 16) start their step through `bin/rust-step.sh`, whose printed
`<name>: judged` summary line is the proof the step ran, and map its outcome:
0 PASS, 4 a judged FAIL, 6 NOT RUN only, 1 the step broke or printed no summary. Every other script exits 1 when its
step printed no summary line.

One more test is ignored:
`cleanup_inspection_stop_with_a_stall_tolerant_test_clock_survives_a_sigstop_longer_than_the_budget`
(a real 21 s SIGSTOP stall). The zone check skips it. It runs as the
`tessera-parity-validation` check in `jin.toml`, level `validation`.

    TESSERA_BIN=<release ccting> crates/tessera/tests/parity/bin/done-4.sh

checks Done 4: Tessera's total wall over its two cold indexes is no more than the fork's total over its two, from the
same run; equal passes. done-4 runs each side under its own names: the fork `CODEGRAPH_*`, Ting `CCTING_*`. Either side exiting non-zero, or a files count that is unread or differs, is a FAIL. It writes
under `PARITY_WORK/done-4`, which must not exist. Exit 0 PASS, 4 FAIL, 6 NOT RUN, 1 a step broke, 2 usage or an
existing folder, 3 not a release build.
The verdict prints one `done-4 run ...` line per run, then `done-4 wall: tessera <T> s, fork <F> s`, then
`done-4 fork settings: CODEGRAPH_TELEMETRY=0 DO_NOT_TRACK=1 CODEGRAPH_NO_UPDATE_CHECK=1 (...)`, then `done-4 CPU and peak:
fork: user and sys CPU and ru_maxrss of the init tree (/usr/bin/time -l); tessera: user and sys CPU of client, server and
builder with their reaped children, peak the max lifetime footprint of client, server, builder`, then the verdict and the
summary. CPU and peak are reported beside wall and never judged. The settings line sits beside the fork's walls only and never labels Tessera's. Off macOS no `TESSERA_BIN` is
needed, and the verdict is the NOT RUN verdict and the summary alone.

    TESSERA_BIN=<release ccting> crates/tessera/tests/parity/bin/done-11.sh [--out FILE]

checks Done 11, the Xiu contract (the server spec's "Answers for Xiu" sections, docs/SPEC-ting-server.md), on the fixture `done/xiu/fixture`. It lists and calls every
Xiu tool over botlink, edits the fixture twice, digests the project tree (everything outside the index folder, `.ccting/`) and the
index around each phase, and asks each `ccting <command> --json` form last. It writes under `PARITY_WORK/done-11`,
which must not exist, with the report in `DONE-11.md` there or at `--out`. One row per requirement: PASS, FAIL with its
owner at file:line, by review with the reason, or diagnostic (the index-write row, reported but never failed). The
summary line is `done-11: judged <n> requirements plus <d> diagnostic: <p> PASS, <f> FAIL, <r> by review`, where `<n>` counts the requirement rows and `<d>` the diagnostic rows. Exit 0 when
nothing fails, 1 when a step failed, 2 for a usage error or an existing folder, 3 when `TESSERA_BIN` is not a release
build, 4 when a requirement failed.

    TESSERA_BIN=<release ccting> crates/tessera/tests/parity/bin/done-13.sh [--out FILE]

and the same for `done-14.sh` and `done-15.sh` judge Tessera's raw answers, never normalised ones, against server spec
rules 45-48, 49-51 and 52-56. Each clones the corpus from `PARITY_WORK/corpus` (made by `bin/prepare-corpus.sh`, which
`done-14.sh` and `done-15.sh` run themselves and `done-13.sh` does not) into a folder under `PARITY_WORK/runs/done-1N`,
indexes it, and asks its forms: `done/completeness/forms.tsv`, `done/uncertainty/forms.tsv`, or every `queries.tsv` row
plus the four freshness cases in `done/freshness/cases/` (edit-while-query, branch-switch, copied-in, cut-short).
Answers go under `PARITY_WORK/done-1N`, which must not exist. The script then runs its step through
`bin/make-step.sh tessera-parity-done-1N` (`harness_done_13`, `_14`, `_15`), by way of `bin/rust-step.sh`, leaving a
make test record. The step prints one line per rule and answer, `rule <n> <answer>: PASS (<zone> <file:line>)` or
`rule <n> <answer>: FAIL: <why> (line <n>; <zone> <file:line>)` (the `line <n>; ` part only when one line decides it; a
verdict can also read `NOT RUN: <why>`), then `done-1N: judged <a> answers, <p> PASS, <f> FAIL, <n> NOT RUN`. Unless
`PARITY_DONE_DOCS` is set, done-14 copies `docs/lanes/resolve.md` from the judged commit into
`PARITY_WORK/done-14/judged/` and keeps it as evidence. Exit codes: 0 every verdict PASS; 1 a step broke or printed no
summary (done-15 also a case script failed); 2 usage, an existing folder, or (done-14) no judged commit; 3 not a release
build; 4 a verdict FAILs; 6 none FAILs but one is NOT RUN.

    TESSERA_BIN=<release ccting> crates/tessera/tests/parity/bin/scorecard-harness.sh [--out FILE]

scores every labelled example (`scorecard/labels/<example>.tsv`) and writes under `PARITY_WORK/scorecard` (it must
not exist); the SCORECARD text goes to `PARITY_WORK/scorecard/SCORECARD.md` or to `--out` (a relative path is from the
caller's folder). It exits 2 on a usage error, a label file with no example, or an existing folder; 3 for a
`TESSERA_BIN` that is not a release build; 1 when a step failed or printed no `scorecard: ` summary line. `harness_score`
(`scorecard/run_score.rs`) reads the answer sets under `PARITY_SCORE_ANSWERS`, renders the whole SCORECARD text
(`render_scorecard_text`) with `PARITY_SCORE_RUN` and `PARITY_SCORE_COMMIT`, prints it, and writes it to
`PARITY_SCORECARD` when set.
