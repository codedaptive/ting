# Mission: Ting

What Ting is, what it must match and when it is done. Bob's decisions, first written 2026-10-30. `docs/adr/` records when each later change was made and why.

## What

Ting is a full Rust rewrite of CodeGraph. It gets us off Node, and gives us a fast, reliable, deterministic coding tool for agents that we control.

Not part of this mission: the later Swift port, which will share the same parsing kernel, and folding Ting into Forge.

## Who and where

- **Team:** team-tessera. team-codegraph keeps maintaining the TypeScript CodeGraph fork.
- **Repo:** `codedaptive/tessera`.
- **License:** MIT, as upstream CodeGraph. Security reports go to security@codedaptive.com.
- **Built with** the current TypeScript CodeGraph fork, once it meets `SPEC-ting-server.md` and has the placement report.

## Names

- The product is Ting. Its command is `ccting`, as Code Chi Ting's charter and the Xiu contract name it.
- `ccting` is the binary's one name. Install places no link, and the command has no second name (`SPEC-install-2026-11-18.md`, items 1 and 4).
- Ting is its own MCP server, `ccting`, and never answers under CodeGraph's name (server spec, "Ting's own name"). CodeGraph is credited as its origin in the README and `NOTICE`.

## How the code is written

All new code follows `CHARTER-small-code-files-2026-10-30.md`.

Ting is a Cargo workspace, shipped as one binary. Its crates are drawn by command:

- the code one command reaches (a CLI command or an MCP tool) is that command's crate;
- code several commands reach is a shared crate below them;
- a crate depends only on crates below it;
- one crate, `cli`, names every command and tool: it holds the dispatcher and the tool registry.

An edit rebuilds its own crate and the crates above it, never the rest, and each crate's tests build alone.

## What it must match

1. **The TypeScript fork, at a pinned release.** The reference is codegraph-hub 1.6.2-sm.12, commit `4fdda779` of the fork. It moves to a later release only when this line changes, so the target never moves under a run. When the fork is abandoned (upstream has taken our fixes, or Ting alone is used), the reference becomes upstream's official release.
   - the same MCP tools and CLI commands, `cycles` and `implementations` included;
   - **on the core answers, the same results or better:** where a name is defined, what calls it, what it calls, and what a change reaches (Done, item 1). The fork is the validation test for these four. What the fork does beyond them, its output text included, is not a requirement;
   - our additions: grep, blast, orphans, suspects, `--fresh`, the worktree lifecycle, and botLink, the one-shot command path for cloud sandbox agents that cannot hold an MCP connection (`SPEC-ting-server.md`, rule 23);
   - the server spec, `SPEC-ting-server.md`.
   - **On the core answers, the fork's code decides behaviour.** What the fork answers, Ting answers, odd edges included, unless a check for correct answers shows Ting's answer is better. What must match is the fork's answers, not its mechanisms.
   - Where another requirement of this mission (the pinned kernel, the Moot Kits, the charter) cannot be met by copying the fork, Ting takes the route that keeps the fork's answers. The difference is recorded: in `docs/MOOT-KIT-ISSUES.md` for a Kit, or as a known difference (Done, item 1).
2. **Languages:** everything CodeGraph supports, all of it before Ting replaces the fork.
   - A bug found in a language is reported to team-codegraph to fix, and Ting matches the fork there until its pin moves.
   - We improve and fix only Swift, Rust and the Apple languages (Objective-C).
3. **The database:** Ting's own format, built on PersistenceKit. It need not read or write CodeGraph's index files: what is compared is answers, not files.

## What it's built from

1. **The parsing kernel:** the parser is `codegraph-kernel` as published by team-codegraph, pinned by commit and copied unchanged into `kernel/`.
   - It keeps its MIT license and attribution.
   - Our own Rust entry point replaces its Node layer (`napi`); that layer's file is not compiled.
   - Its grammar version pins stay as team-codegraph has them.
   - A fix goes to team-codegraph, and Ting moves its pin. Ting carries no change of its own.
   - `docs/KERNEL.md` records the commit pinned.
2. **Moot:**
   - **PersistenceKit, QueueKit and CorpusKit:** used as they are, from the published Moot library repos (`moot-system` for PersistenceKit and QueueKit, `moot-memory` for CorpusKit; checked out under `~/devlop/published-moot-libs`), at one release tag: a tag, never a branch. They move together because they share PersistenceKit's types. `Cargo.toml` names the tag: v1.1.8, the public Moot SDK release that carries the Kit calls Ting uses (Bob, 2026-12-09). No vendored copy of the Kits and no private repo stands in for them.
   - **All work in a Kit's domain goes through that Kit's public surface:** the index store through PersistenceKit, the builder queue through QueueKit, search through CorpusKit. There are no side doors: no direct SQLite or other engine access beside a Kit, no reading or writing a Kit's own tables or files behind its API, and no second implementation beside a Kit of what the Kit does. Production code does not use `rusqlite`; it is a dev-dependency, for test oracles and making fixtures.
   - **A Kit problem is listed and worked around, not patched.** Each one goes in `docs/MOOT-KIT-ISSUES.md` with its workaround, and the workaround stays inside the Kit's API. The list is rechecked at each new Moot release; a fixed problem is closed and its workaround removed.
   - **AriaMcpKit:** not used directly. It's the starting point for a new MCP server written to the small-files charter.
3. **Vendored grammars:** a grammar the build compiles from C is vendored in the repo and never fetched at build time.
   - The kernel's own are under `kernel/grammars/`. The others are under `kernel-grammars/grammars/`, and its `SOURCES` file gives each one's source and pin.
   - objc, arkts and cfml are built like every other language, large as their grammars are. They come last in extract's grammar order, cfml last of all.

## Beyond the fork

- **Slop receipt** (Bob, 2026-11-02): `SPEC-slop-receipt-2026-11-02.md`. It is built last, after every other piece of work in this mission, and it stays outside Done.
- **Reading history** (Bob, 2026-11-11; `~/dev_docs/forge-design/7-TO-TESSERA-reading-history.md`). Ting gives the reading half of version control: the functions changed between two commits, who those changes reach, the tests for changed files, and an index that knows its commit. It reads version control and never writes it. The index layout and the one version-control seam are in the server spec (rules 3, 7, 11 and 19).
  - The fork's `blast`, `orphans`, `affected` and `--fresh` cover most of it.
  - The new parts are the signature/body split with the kit on each row, a query over any two commits, and refusing to answer (or saying so) when the index is not at the commit asked for.
  - The new parts are counted on their own, beside the comparison with the fork. They stay outside Done.
- **Shallow kits** (Bob, 2026-11-17; `~/dev_docs/forge-design/13-TO-TOOLS-deep-modules.md`, section "Tessera"). A kit is a crate or a package. Ting reports, per kit, each exported symbol and the other kits that use it, and names one that no other kit uses. It also reports each kit's count of exported symbols beside the count used by another kit, so a kit's interface can be watched over time. Ting reports; it judges nothing and refuses nothing. It stays outside Done, which is the note's default (`:53`).
- **What a test reaches** (Bob, 2026-11-17, #12831 and #12916; the same note, section "The tests of a deep kit"). For a test, Ting reports whether the code it reaches touches git, a file, a process, the clock, the network or the environment. It follows the calls into other kits, and for each kit reached it says whether the test used only what that kit exports. Bob approved "pure" as the line between a ZUT and a ZIT, and ruled that a ZUT may also use the pure exports of a kit below its own; this is the fact a script needs to check both. Ting reports; it sorts no test. It stays outside Done: Done is a closed list, only Bob adds to it, and he has not added this.
- **Install** (Bob, 2026-11-18). `ccting install` and `ccting uninstall`, on the contract Ting, Mortar and Temperare share, modelled on `mootx01 install`: `SPEC-install-2026-11-18.md`. It replaces the fork's installer. It stays outside Done.
- **Tokens saved** (Bob, 2026-11-20). Every answer that replaces reading opens with an estimate of the tokens it saved: `SPEC-ting-server.md`, rules 24 to 31. It is a milestone after Done.
- **Three reports from pstack** (Bob, 2026-11-20, #15236: "These need to be converted to instructions to the teams"; `~/dev_docs/forge-design/22-TO-TESSERA-pstack.md`, items T6 to T8; the techniques are in `16-PSTACK-techniques.md`). Each is a report: Ting judges nothing. They stay outside Done.
  - **T6, where a symbol leaves the call graph.** An answer about what a change reaches (`impact`, `blast`) also marks the places a caller list cannot follow: the symbol is serialized, named in a query string, crosses a foreign-function boundary, or is read from the environment or a flag. Done when the reach of a symbol lists these marks beside its callers, as places to look and not as the whole reach. It is the same kind of mark as "What a test reaches" asks for. The marks are a section of their own after the callers, one line per mark with its file, line and kind, and the section names the languages it has no rules for. The callers above it stay equal to the fork's; the section is one known difference.
  - **T7, a symbol's history.** For one symbol, the changes that touched it, oldest first, with what each change said. Done when one question returns a symbol's changes and says where the history has a gap. What a change said is not always the reason for it, and the answer does not claim it is. It is a new command and MCP tool, and it reads through the version-control seam (server spec, rule 19).
  - **T8, an interface with one implementation,** counted in the slop receipt (`SPEC-slop-receipt-2026-11-02.md`) beside the trivial wrapper and the single-use callable. Done when the receipt counts it. It is a count, never a finding on its own: one implementation is often right. It is built with the slop measures crate.
  - One more waits for Tensile, the proving tool, to have a team (its team status: `MISSION-tensile-2026-11-20.md`; the report's wording: `~/dev_docs/forge-design/22-TO-TESSERA-pstack.md`, its last paragraph): whether anything in a named set of files or functions changed between two commits, where a function that moved is the same function, and "cannot tell" where that is unclear. Version control's rename detection is not used for this (server spec, rule 11); how a moved symbol is known stays Ting's.

## Left out

The UI (`ui/`, `ui-server/`), the fork's installer, upgrade, telemetry and hub-release. Ting is an agent tool and ships as one binary; it installs itself as `SPEC-install-2026-11-18.md` says.

## Done

Done has three parts, and Ting is finished when all three are met: the core answers at least as fast, the rest of the charter, and the promises an outside reviewer checked.

### First part: the core answers, at least as fast

The TypeScript fork is the validation test for the core answers: where a name is defined, what calls it, what it calls, and what a change reaches. On those, Ting gives the same answers as the fork or better, at least as fast. What the fork does beyond them is not a requirement of Done.

1. **Same core answers:** Ting and the fork index mootx01-ce at a pinned commit, and each core answer matches: the same symbols, files and lines.
   - Better passes. A result is better when the fork misses it or gets it wrong, and a check for correct answers shows it.
   - Output text, and answers outside the core four (status counts, index summary lines, JSON fields), are not compared for Done.
   - An answer that differs only because Ting's pinned kernel differs from the reference fork's is a known difference, not a failure. Each one is listed (`crates/ccting/tests/parity/known-differences.tsv`).
   - A difference that no row covers and no check shows better is a failure.
2. **The core answers stay right on changing code:** sync after edits, worktree copies, idle close and the builder queue are tested with scripted edits and worktrees on a throwaway clone. The same script runs against both tools, and their core answers match, as item 1 judges them.
3. **Every language:** each language CodeGraph supports indexes a public sample repo with no crash, kill, hang or empty graph, and its core answers match the fork's, as item 1 judges them.
   - The sample repos have a permissive license and modest size, and are pinned to a commit. They are checked out under the folder `LANG_TEST_DIR` names. When that folder is missing, every language is reported as skipped, never as passed.
   - Swift, Rust and Objective-C also get checks for correct answers, since matching the fork passes a bug both tools share.
4. **At least as fast:** a cold index of mootx01-ce, by the release build with default settings, takes no more wall time than the fork's. Both run back to back on the same clone and machine.
   - The cold index loses no file and is not killed.
   - It is judged on the machine as it is. There is no timed run on a quiet machine, nothing waits for a quiet window, and no load threshold gates a run.
   - The bar is the fork's wall time in the same counted run, at whatever load that run sees.
   - The load, CPU (user and sys) and peak memory are written beside each wall time.

### Second part: the rest of Ting's charter

5. **MCP over HTTP:** agents reach the one server over MCP streamable HTTP on 127.0.0.1, and `serve --mcp` is the fallback (server spec, rules 20 to 22).
6. **The overlay index:** a working folder that changed only some files is answered from a small index of those files, read on top of the index of the folder it came from. Nothing is copied. When that work lands, the base index is updated for the changed files only.
7. **The command line through the server:** `ccting` sends each question to the one server. No command opens an index itself.
8. **Search without `rg`:** text search reads Ting's own index. It runs neither `grep` nor `rg`.
9. **One version-control library:** every question to version control goes through the Code Chi VCS library (`ccvcslib`), so another system can replace git without changing anything that calls it.
10. **Windows:** Ting builds and runs on Windows, by design: every call that only Unix has also has a Windows form, and every test is written to hold on every system. Review checks this. No run on Windows or Linux is part of Done; a defect found there later is fixed forward.
11. **The Xiu contract:** Ting serves parts A, B and C of `~/dev_docs/forge-design/charters/xiu/SPEC-ting-xiu.md`.

### Third part: the promises kept

A blind outside review of Ting (Bob, 2026-12-02) found promises the answers do not yet keep. The code is brought up to each promise; a promise is never weakened to fit the code. The rules for items 13 to 15 are in the server spec, rules 45 to 56.

12. **Two scorecards, kept apart:** one for parity, one for correct answers. Both numbers are published at the commit Done is judged on, side by side, and never added together or averaged.
    - **Parity** is item 1's count over the core answers: matched, better, known difference and failed.
    - **Correct answers** are measured against a labelled example set. Each example is a small repo with its correct answers written down: where each name is defined, what calls it, what it calls, and what a change reaches. It covers four kinds of hard case: ambiguous names, dynamic dispatch, generated code and incomplete repos (a missing dependency, a file that does not parse, a sparse folder with no base).
    - **The labels are independent.** Whoever writes them has never seen an answer from Ting or the fork for that repo, and is not in a lane that writes the resolver. The labels are committed before either tool is run on the set, and they are never changed to agree with a tool. A label later shown wrong is corrected with the reason, and the correction is listed beside the scorecard.
    - **What is counted:** for each kind of case and each core answer, how many expected entries Ting returned (recall) and how many entries it returned were right (precision). The same is counted for the fork, beside it. The number of right and wrong edges in each confidence band is also counted (server spec, rule 51).
    - **Where they are published:** the README gives both numbers. `docs/SCORECARD.md` gives the full tables, the commit they were run at, and every example Ting gets wrong.
    - The correct-answers number has no pass mark. Item 12 is met when both scorecards are published for the Done commit, every wrong answer is listed, and each one is either fixed or sent to the lane that owns it as an open order.
13. **No answer passes an absence off as a fact:** every `callers`, `impact`, `orphans` and `affected` answer says whether it is complete or may be missing edges, and why (server spec, rules 45 to 48). "No callers found" is never shown as "no callers exist". `affected` says it is graph reachability, not test coverage.
14. **Uncertainty travels with the answer:** `explore`, `impact` and `affected` mark each low-confidence or name-only edge where it appears, not only in `suspects`. What the confidence number means is documented before any answer shows it, and it is never presented as a probability (server spec, rules 49 to 51).
15. **A freshness contract:** each answer names the index state it came from, and the source and the relationships in one answer come from the same state (server spec, rules 52 to 56). Tests cover edits made while a query runs, branch switches, indexes copied in from a sibling worktree, and rebuilds that are cut short.
16. **A portable build:** anyone can clone Ting and build it on macOS, Linux and Windows.
    - No path names one machine: not in a `Cargo.toml`, a build script, the `Makefile`, cargo's config or a script the build runs.
    - The build fetches nothing private. Every dependency comes from a public source: crates.io, a public repo at a tag or a commit, or the repo itself. The Moot Kits come from the published Moot repos ("What it's built from", item 2).
    - It is met when a fresh clone builds and passes `make check` on macOS, as a user with no access to any private repo and no settings carried over from this team's machines. The record names the commit and the command run. Linux and Windows are met by design, as item 10 says, with no run.
    - The Kit calls Ting uses are published in the public Moot SDK v1.1.8 (Bob, 2026-12-09; "What it's built from", item 2). Item 16 does not hold Done: the third part is met by items 12 to 15 (Bob, 2026-12-07).

When all three parts are met, Ting replaces the TypeScript fork.
