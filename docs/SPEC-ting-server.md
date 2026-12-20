# Ting server spec

What the server does. Bob's decisions, first written 2026-10-30. `docs/adr/` records when each later change was made and why. Sessions reach the server over HTTP or through the `serve --mcp` fallback (rules 20-22), and the launch settings below travel either way.

## Ting's own name

0. **Ting answers as `ccting`, never as CodeGraph** (Bob, 2026-12-10: "ting should not impersonate codegraph; it should register as mcp__ccting__*; the codegraph name doesn't belong to us"). From 0.2.0 this rule overrides every name in the rules below that follows the fork's:
   - **The MCP server** answers `initialize` with `serverInfo.name` `ccting`. Its instructions, help and every user-facing line say Ting, never CodeGraph (`CodeGraph not initialized` becomes `Ting not initialized`).
   - **Tool names** have no `codegraph_` prefix: the fork's `codegraph_explore` is `explore`, and so for every tool; a client that registers the server as `ccting` sees `mcp__ccting__explore`. Xiu's tools are the command's word with `_` for `-` (`symbols_in`, `orphaned_by`, `inline_check`).
   - **Environment variables:** every `CODEGRAPH_*` the rules name is `CCTING_*` with the same meaning (`CCTING_DIR`, `CCTING_STATE_DIR`, `CCTING_NO_DAEMON`, `CCTING_MCP_TOOLS`, and the rest). The old names are not read.
   - **The index folder** is `.ccting/` (and `.ccting-*` where the rules name `.codegraph-*`). **Project files** are `ccting.json` and `.cctingignore`. Ting never reads, writes or removes `.codegraph/`, `codegraph.json` or `.codegraphignore`; `uninit` removes only `.ccting/`. There is no migration: an index left by 0.1 is not read, and 0.2 builds a new one.
   - **Ting's own names in code and protocol** carry no CodeGraph name either (Bob, 2026-12-10, creator #25156): the CLI-to-server methods are `ccting/cliCommand`, `ccting/cliToolCall`, `ccting/indexWrite`, `ccting/releaseProject` and `ccting/projectRegister` (which answers that registration is no longer needed; rule 10), and the notification `ccting/indexWriteEvent`. The hello lines' keys are `ccting` (server) and `ccting_client` (client); a 0.1 server, which says `codegraph`, is not recognised and reads as unreachable (no migration, and its state folder differs). The name stays only where it means upstream CodeGraph: port-origin lines, parity, measurements against it, credits, and ADR history.
   - **HTTP headers** (rule 21) are `Ccting-Launch-Dir`, `Ccting-Focus`, `Ccting-Tools` and `Ccting-Session`; the `Codegraph-*` names are not read.
   - **The index folder ignores itself.** The `.gitignore` that `init` (and a seed) writes in it is `*` alone, with no `!.gitignore` line, and its comment says Ting, so git shows nothing of the folder, not even that file.
   - **Install** writes the client entry as server `ccting`; the worktree hook matches `mcp__ccting__.*`; the prompt hook and the bundled skill say Ting.
   - **Parity** compares the fork's `codegraph_X` with Ting's `X`, and its folders and variables likewise; the answers compared are unchanged.
   - **One name everywhere** (Bob, 2026-12-10, creator #24682: "one name everywhere"). Nothing a user sees says Tessera or CodeGraph: the index file is `ccting.db` and the search files beside it `ccting-search.db` (with its delta and base files named the same way), the state folder `~/.local/state/ccting`, the config folder `~/.config/ccting`, the skill `ccting`, the tokens-saved tag `[ccting]`, and the build command names the package `ccting`. There is no migration from the old names: 0.2 starts a new state folder and a new index. Names no user sees, such as a Kit id, are not covered.

## Server

1. **One server per computer.** It serves any repo or directory on the machine. It starts on first use, from a command or `serve --mcp` (rules 22 and 39), without a login service (ADR 0114).
   - **It ends when idle.** Once it has had no activity for **24 hours**, no client is connected (no MCP session, no `serve --mcp` connection, no command waiting on an answer) and no builder has a job queued or running (rule 9), it stops the builder process and exits, so every hold the builders had ends with them. The next command or session starts a server again.
   - **A server whose state directory is gone exits**, with the builder process: no command can reach it any more. It checks at least once a minute.
   - **Every `ccting` process raises its open-files limit when it starts** (Orc-Ting, 2026-12-19, #28770, creator #28767). On Unix it raises its soft limit to its hard limit, on macOS no higher than `kern.maxfilesperproc`, or `OPEN_MAX` (10240) when that cannot be read. It never lowers the limit. A failure is printed once on stderr and is not fatal. Windows is unchanged.
2. **Databases on demand.** A database is opened when a call needs it and closed after **10 minutes** idle. There is no limit on how many are open at once.
   - **Opening an index takes the builder's hold on that root and folder,** in whichever index folder the index is: `.ccting` or another the call names (rule 39). The hold starts the watcher, and the catch-up that reads what changed while nothing watched, in that folder.
   - **Closing an idle index also ends the builder's hold on that root and folder:** its watcher stops and it lets go of the writer lock. A hold with no open index, such as one the builder took for a command's job, is idle from the end of its last job.
3. **An index covers the paths its folder holds, and its chain covers the rest.** For a full working copy, that is the whole repository.
   - A flat folder (rule 11) covers the paths it holds, and so does a folder whose lineage has no layer below its own. A sparse one of those leaves the paths it does not hold out of its answers, as the fork leaves out files that are not on disk.
   - A folder with layers below its own answers for its whole chain (rule 11). A path its own layer does not hold is answered as the layers below it have it, so a sparse folder answers for the paths it does not hold as its chain has them (Bob, 2026-12-20, creator #29885).

## Launch settings (headers over HTTP, flags on `serve --mcp`; rule 21)

4. **Repo anchor.** The session's launch directory fixes its repo. A call whose path is outside that repo is rejected. A `ccting` command's anchor is the repo of the index it picked (rule 39).
5. **Focus.** `--focus <dir>` (repeatable) applies to the session and all its subagents.
   - Finding tools (search, explore, grep) default to the focus directories, and the caller can ask for the whole repo.
   - Impact tools (callers, impact, blast) always cover the whole repo, and list results outside the focus separately.

## Calls

6. **Every call needs a root path** (`projectPath`). A call without one gets: "missing argument: root path to the code you wish to query".
7. **Worktree hook** (optional, shipped with CodeGraph). A Claude Code `PreToolUse` hook on `mcp__ccting__.*` sets `projectPath` to the working-copy root of the calling agent's `cwd`.
   - **When deployed, it always wins.**
   - **When not deployed,** callers pass the path themselves.
   - **Either way, a call on a folder in version control is answered over its chain.** The folder's own layer answers where it holds a path, the layers below answer the rest, and they are merged into one answer that covers the whole repository (rule 11).
8. **No security or access control of Ting's own** beyond the repo anchor. The fork's own refusals stay, since Ting answers as the fork does (MISSION): a call whose path, or the index root it resolves to, is a sensitive system directory is refused in the fork's words, on every tool call that opens an index (fork 4fdda779 `src/mcp/tools.ts:2696-2705`, `:2736`, `:2955`). The fork's private state stays too, and it is not access control in this rule's sense, which is about the calls that are answered. The state folder, the lock and record files written in it, and the socket or pipe belong to the user who runs the server alone: on Unix by the fork's modes (0700 and 0600; fork 4fdda779 `src/extensions/host/server/state-dir.ts:109`, `src/mcp/daemon.ts:282`), and on Windows, where those modes do nothing, by owner-only access, their Windows form (MISSION, Done 10).

## Index building

9. **One builder process does every index write, through its workers, and a repository's layers build side by side** (Bob, 2026-12-20, creator #29885; Bob's items of 2026-12-17, #27361, were a tactical instruction for the running line, creator #29878). The server starts the builder process when a repository has work for it. The process keeps one state folder (rule 44's `builder.pid`), one queue and one record of every repository's layers.
   - **A repository** is a repository's main working tree and its linked worktrees, which share one git directory. A flat folder (rule 11) is a repository of its own.
   - **Each job runs in a worker process that runs no other job meanwhile.** A worker may run one layer's jobs one after another, keeping its open handles. Workers end with their builder process.
   - **Jobs on one layer run one at a time; jobs on different layers of one repository run at once,** up to `CCTING_LAYER_JOBS` (default 2). A layer is a root, a ref's layer, or a folder's own layer (rule 11).
   - **At most 3 cold builds run at once on the machine** (rule 10). A cold build is a root's build from nothing, or a flat folder's.
   - **Three requests never queue on a builder:** `status`, the open of a folder, and `project list`. Each is answered from the layers as they stand.
   - **A repository's jobs end when it is idle:** none of its jobs is queued or running and none of its layers is open (rule 2). Its holds end with them. The builder process exits once no repository has had a job for 60 seconds (`CCTING_BUILDER_IDLE_EXIT_MS` sets another delay, in milliseconds), and the server starts it again when one is needed. A request that reaches the process as it exits is sent again to the next one, never failed.
   - **One builder process per state folder** (creator, 2026-12-18, #27641). A server that starts while a builder process of an earlier server still runs on its state folder stops that process. A builder process that finds another one holding the state folder (rule 44's `builder.pid`) stops it too, and takes the folder and runs its first job only once the old one has ended. So two builder processes never run jobs on one state folder, and a new one never refuses to start because an old one runs. Jobs the stopped process was running are cut short, as when it is killed, and are run again as rule 56 runs any job that did not finish.
     - **A builder process ends with its server** (Orc-Ting, 2026-12-18, #27632). When the server that started it is gone, the process exits. A job it is running that does not finish as it exits is cut short and run again as rule 56 runs any job that did not finish. So no builder process outlives its server.
10. **No job waits on another repository's, and no layer waits on another's except the layers below it.**
   - **Each layer runs one job at a time,** and no job preempts another. Jobs queued on one layer that would do the same work are one job, and watcher syncs queued on one layer are one job over all their paths. A job is cancelled only when its folder is gone (below).
     - **A job a caller asks for runs first** (Orc-Ting, 2026-12-19, #28712, creator #28711). A call asks for a queued job when it waits for that job, as a command waits for its own (rule 40), or answers in its stead because the job has not run: rule 39's building note, or rule 11's guidance while a layer catches up (No mixed revisions). From then on the job runs ahead of every queued job no caller has asked for. Within each of the two, jobs run in the order they were queued.
     - A job that an asked-for job waits for is asked for too, such as the build of a layer below that a layer's job waits for (below). A running job is never stopped for one.
     - `status`, as a command or a tool, and `project list` read the queue and ask for nothing, since reading `status` changes nothing (below).
     - Rule 39's queue place counts the jobs that will run before the job as the queue stands, so it is the place after a move.
   - **Jobs for a folder that is gone are dropped** (Bob, 2026-12-20, creator #29885). The builder drops a queued job whose folder no longer exists when it takes the job, and drops every such job when it starts. A caller that waited gets the failure that names the gone folder.
   - **Every job has a deadline** (Bob, house rule 3, creator #27986; the deadlines are Orc-Ting's, #27988). It is counted from the job's start, not from when it was queued:
     - a cold build (below): 60 minutes;
     - a catch-up, a layer's build, a ref layer's move, and any job not named here: 20 minutes;
     - a sync, a watcher's sync included: 10 minutes.

     `CCTING_COLD_BUILD_DEADLINE_MS`, `CCTING_CATCH_UP_DEADLINE_MS` and `CCTING_SYNC_DEADLINE_MS` set other bounds for the three, in milliseconds.
     - The builder stops a job past its deadline. A job that does not stop within 30 seconds ends its worker alone (Bob, 2026-12-20, creator #29885: "A job's deadline ends only that job, never the whole builder"). No other job, hold or worker ends with it, and the builder process goes on.
     - The stopped job is cut short (rule 56): its index keeps its incomplete mark, or its last finished state, and the next sync on it finishes the work as rule 56 says. Its caller gets a failure naming the deadline it passed. Ting never queues it again on its own in a loop (below).
   - **The layers of a repository build side by side, and so do different repositories' layers.** Jobs on different layers of one repository run at once, up to `CCTING_LAYER_JOBS` (rule 9). The one wait between them is a layer's wait for the layers below it.
     - **A layer waits for the layers below it and never fails for want of them** (creator, 2026-12-18, #27641). A layer's job that finds a layer below with no finished build, and no build of it queued or running, queues that build ahead of its own. A layer below with no finished build is never the layer's failure, so `status` never shows the layer's build failed for it.
     - While a layer's job waits, the builder runs other layers' jobs, so no other layer waits behind it.
     - When the build below finishes, the layer's job runs without waiting for another call. When it fails, the layer's job stays queued, and the next open of the folder queues the build below again, as a failed build is run again (below), never in a loop.
     - **A layer also waits while a job writes a layer below it** (Orc-Ting, 2026-12-18, #27709). A layer's job that finds a job under way on a layer below (its build, a move, a catch-up, a sync or a rebuild) cannot take that layer's revision without mixing revisions (rule 11), so it waits for that job as it waits for a build below. It never fails for it, other layers' jobs run meanwhile, and it runs when that job ends, without waiting for another call. Answers through the folder meanwhile give the building note while the layer has no finished build (rule 39), and otherwise answer as rule 11's "No mixed revisions" says.
   - **At most 3 cold builds run at once on the machine** (Bob's item 4). A cold build is a build from nothing of a root or of a flat folder's index: a first build, `index`, or a rebuild (rule 56). A ref's layer, an own layer, a move, a catch-up and a sync are not cold builds and take no slot.
     - A cold build waits for a slot while 3 run. Slots go first to the waiting builds a caller has asked for (above), then to the rest, each in the order they were queued.
     - While a cold build waits for a slot, the builder runs other layers' jobs, so they never wait on another repository's builds.
     - Each cold build sizes its resolver pool against the memory available when it starts, not the machine's whole memory.
     - **A cold build works in memory only when it fits** (Coord-resolve, 2026-12-19, #28765; Orc-Ting, #28783; reservations, ADR 0150). Its share is the memory available when it starts, less the estimates the cold builds already running in memory reserved. It reserves its own estimate when it chooses memory, changes the reservation with each new estimate, and releases it when it ends, however it ends. After its scan, it estimates its peak memory from the count and size of its files, before it reads them, and holds what it extracts in memory only when that estimate fits its share. Before it resolves, it estimates again from the counts of its files, nodes, edges and references, and resolves in memory only when that estimate fits. When either estimate does not fit, the build goes through the index on disk from there on, and first writes there what it holds. Both ways build the same index; the way through the disk is slower, and never fails for want of memory.
   - **Three requests never queue on a builder** (Bob's item 3): `status`, the open of a folder, and `project list`. Each is answered from the layers as they stand, and never waits on a job.
     - **`project register` records nothing** (ADR 0150). It answers that registration is no longer needed, because a folder's chain comes from version control (rule 11), and exits 0.
     - `status` on a folder in version control says how its own layer's build stands: queued, running, failed with the build's message, or built. A failure stays shown until a newer build of that layer starts. Reading it changes nothing. In JSON it is `"layerBuild": {"state": "queued", "queuePlace": <N>}`, with rule 39's place, or `{"state": "running"}`, `{"state": "failed", "message": "<the build's message>"}` or `{"state": "built"}`.
     - `status` on a folder whose own layer or flat index a running `index` or `uninit` is rebuilding or removing (rule 40) reads nothing, so it never waits on that job. It says the index is being rebuilt or removed, in JSON `"indexJob": "rebuildingOrRemoving"`, and gives `incomplete-index` in rule 45's completeness line and object, as rule 56 gives it.
     - **`status` reads through an open of its own** (Bob, through creator, 2026-12-19, #28985: "One repository's build or catch-up must not slow another repository's status: status reads use their own connection and never wait behind the builder"). It reads each index through an open that only `status` uses, never the open the tool calls share, so no tool call's open or read, on that repository or another, makes it wait. A rebuild or removal (rule 40) that closes the server's handles on an index waits for a `status` read already under way on it, which the bound below ends. A `status` that comes meanwhile reads nothing, as the line above says.
     - `status` on a folder with a layer below its own that has moved (rule 11, No mixed revisions) gives the layer's format and state, the guidance rule 11 gives an answer that cannot wait for the layer's catch-up (in JSON its `message`), and the layer's build as above. It reads no counts and no changes, since read through the layer they would mix revisions, and it asks for, queues and starts nothing. Those parts are not late, so it names none as not read in time, and it exits 0.
     - **`status` answers within 2 seconds** of the server receiving it (Bob, house rule 3, creator #27986; `CCTING_STATUS_DEADLINE_MS` sets another bound, in milliseconds).
       - It always gives the root and the index's format and state, which it reads from the index's own metadata. When it gives them without the rest, they are two lines, `Index:   <state>, built with <version> (extraction <n>)` and rule 56's `Format:` line, and in JSON the full answer's `"index"` object with only `builtWithVersion`, `builtWithExtractionVersion`, `currentExtractionVersion`, `storeFormat`, `currentStoreFormat` and `state`. The state is `indexing`, `complete`, `partial` or `failed`; a value the metadata does not hold is `unknown`, in JSON `null`.
       - Whatever else it has not read by then, such as counts, the changes on disk or a builder's answer about a build, it leaves out. It names those parts in one line, `Not read in time: <parts>`, and in JSON as `"notReadInTime": [<the JSON keys left out>]`.
       - **It reads every part in time, on every folder** (Bob, through creator, 2026-12-19, #28941: "Status must answer every field, quickly, on these folders"). Leaving a part out is rule 74's `status-deadline` fault, never the way `status` answers a big folder: on every folder Ting serves, whatever its size and while builds run, `status` reads every part within the bound.
       - It never says an index is up to date unless it read what shows it (rule 56).
         - **A quiet watch shows nothing changed only while HEAD is the recorded commit** (Orc-Ting, 2026-12-19, #28786, creator #28767). `status` may skip counting the changes on disk when the builder's watch on the root has nothing pending, but only while the folder's HEAD equals the commit its index records and the watch's record stands, as the two lines below say: a settled index, the hold's first catch-up finished, and a watch neither degraded nor recovering. When HEAD has moved or cannot be read, or the index records no commit, it counts the changes, within the bound above. A checkout, merge or rebase made while nothing watched the folder moves HEAD and its files without the watch seeing either.
         - The commit an index records narrows the count only while its rows are its last finished state under the scope it records. On an index with rule 56's incomplete mark, or whose scope digest has moved (rule 11, Scope files), the rows may differ from the disk at paths version control does not name, so `status` counts the changes over the whole tree, within the bound above. It queues nothing for that, so it counts this way until the next sync or catch-up records the index's new state.
         - **The watch's record narrows it further** (Bob, through creator, 2026-12-19, #28985: "Changes: take them from the watcher's recorded state, not a whole-tree walk on every status"). While HEAD is the recorded commit and the index's rows are its last finished state, `status` counts only the paths the builder's watch has recorded as changed and not yet synced, and none when it has recorded none (the skip above). The record stands for the changes only once the catch-up the builder runs when it takes its hold on the root (rule 2) has finished, since that catch-up reads the edits made while nothing watched, and only while the watch runs undisturbed: not degraded, and not catching up after a held writer lock (rule 16). Otherwise `status` counts as if there were no watch.
     - The open of a folder in version control serves reads at once. While its own layer has no finished build, the open answers the building note without waiting. A catch-up it needs is queued without waiting for it, and a call that needs that catch-up answers as rule 11's "No mixed revisions" says.
     - A build of a layer that failed is run again as rule 56 runs any job that did not finish: when no build of the layer is queued or running, the next open of the folder queues one, without waiting for it. So the building note never waits on a build that nobody will run.
     - **A failed open or build is never queued again in a loop** (creator, 2026-12-18, #27672). Ting never queues it again on its own. The builder does not retry a job that failed; a catch-up waiting out its backoff because another writer held the index (rule 16) has not failed. Only an open or a command a caller asks for queues it again, once for that call, as above.

## Worktree indexes

11. **A folder's index follows its version control ancestry** (Bob, 2026-12-20, creator #29885: "layers follow the VCS ancestry only (origin -> branch -> branch); a query walks request -> zone -> head and the first hit wins; Ting asks ccvcslib for depth and ancestors (and 'flat' for a non-VCS folder) instead of git").
   - **The chain.** Ting learns a folder's lineage from ccvcslib alone (its `lineage` and `lineage_watch_paths`), never from version control another way.
     - A folder ccvcslib answers `flat` for has one plain index in its index folder (rule 39).
     - Any other folder's index is a stack of layers: the **root** at the bottom; a **ref's layer** for each branch in its lineage above the root, standing at the commit the branch points at; and the folder's **own layer** on top.
     - A lineage of one layer leaves the folder its own layer alone, read whole from its disk, as a plain index.
   - **What a layer holds.**
     - The root holds every path in scope at its commit.
     - Every other layer holds exactly the paths whose content differs from its parent's: for a ref's layer, the changes ccvcslib gives for it; for the own layer, the top's changes, the folder's uncommitted paths, and the paths whose scope differs from its parent's (Scope files).
     - A path its parent holds and it does not is a **tombstone**.
     - No layer holds a copy of a row another layer holds, and none holds a path with the same content as its parent's.
     - **A node that only moved keeps its id below.** A node's id carries its start line, as the fork's do. So a layer records, for each node of a path it holds that pairs with a node the layers below give that path (as one index's sync pairs a file's nodes when it extracts the file again), the id below. Through the layer, an edge below into that id is an edge into the layer's node: it is among the node's callers, and an override names it by its key in the view below. Such an edge is neither copied nor resolved again. The pairs are made against the layers below as they stand, each time a job writes the path or a move below changes it, never through the layer's earlier version of the path.
   - **Where layers come from and where they are kept.**
     - Every read a job makes goes through one file source: a file's text and size, a folder's listing, and the scope and project-configuration files. That covers the files it extracts, and those that resolution, module configuration, framework detection and synthesis read.
     - For the root and each ref's layer, that source is their commit through ccvcslib, never a checkout: its tree, with each file's size, and its blobs read in chunks. An entry that is not a file is passed over as the disk walk passes it over, and a file over the size limit is skipped by its size before it is read. A path inside the repository is read from the commit; one outside it is read from the disk.
     - For the own layer it is the folder's disk, except a path its HEAD changed that its folder does not hold (sparse), which is read from HEAD's commit.
     - The root and each ref's layer are kept once per repository in the server's state folder, each in a folder of its own. Every folder whose chain names that branch uses the one layer.
     - The own layer is kept in its folder's index folder (rule 39).
     - Each layer keeps its own search index of the rows it holds, with its totals and the totals of the rows it hides below.
   - **Merged answers. A query reads the layers from the top down, and the first layer that holds a path answers for it;** a tombstone answers that the path is absent.
     - A search reads each layer's search index, drops the hits a layer above hides, and scores what is left together with the totals of the whole view. Rows are ordered layer by layer from the bottom.
     - No edge below points into a node a layer above replaced with no pair: that layer resolved the edge again (A layer's job, below).
     - A merged answer equals the answer from one index synced with the same changes, with two exceptions: a synthesized edge between two paths that no layer above the root holds stays as the root has it, even where a change in a layer would alter it on one index (for one, a callback registered in a changed file between functions in two unchanged ones); and search hits with equal scores may come in another order.
   - **What a layer resolves again: its reach.**
     - A layer differs from the layers below it only by what it holds: the definitions in its paths (its **definition delta** against the layers below: the names whose definitions differ, path by path; a name's definitions differ between two versions of a path when one defines it and the other does not, or when a node of that name in either has no pair in the other, such as a function that became a method), the module configurations in its paths (rule 62), and the nodes of its paths that pair with none below. These differences reach the references that one index's sync would reach from them. They are the layer's **reach**.
     - A reference whose source is below can bind otherwise in the layer's view only if the layer's reach holds it. The layer holds an **override** for exactly the references that do: the binding in its view, which hides the one below. An override is an edge, or the reference parked where below it is bound.
     - Each override records every part of the reach that holds it: a name, a language's configuration, or a node with no pair. The layer keeps it while any of those parts is in its reach, and drops it when the last one leaves; the layers below then answer for that reference again.
     - **Pending and parked.** A reference is **pending** while a job that has not finished has yet to resolve it, and **parked** when it was resolved and no target was found. A layer never resolves the references pending in a layer below: they are that layer's work, and until it finishes, answers through the folder say the index is incomplete (rule 46). A parked reference below that the layer's reach holds is resolved again in the layer's view; when it binds, the layer writes the edge as an override, and when it still finds no target, the layer writes nothing.
     - Nothing from below is copied into a layer. It holds its paths' rows, tombstones, pairs and overrides.
   - **A layer's job is one index's sync, read through the view and written into the layer.**
     - **Its own edits** are the paths whose content it changes, and those that enter or leave it.
       - It extracts them and resolves the references in them.
       - Before it writes a path, it reads every edge into the path's nodes as the view has them, from any layer. An edge in the layer's own rows moves onto the node that replaces its target (the layer's new node paired with its old one), or goes back to its reference and is resolved again when none does, as on one index. The path's pairs are then made against the layers below. An edge below whose target has a pair needs nothing. An edge below whose target has none goes back to its reference and is resolved again in the layer's view.
       - For the names in the edits' definition delta and the languages whose configuration they change, it resolves again the bound and parked references below that its reach holds, within the sync's ceilings.
       - It writes an override where a binding differs from below, and drops the overrides whose parts of the reach the edits all removed.
     - **A catch-up over a move below** does what one index's sync does for the move's changes, as the layer's view sees them. The move's changes are the **moved paths**: the paths whose content or presence changed in the view immediately below the layer. The root and a ref's layer, read with the layers below them, give the tree of their commit in scope, so for a layer over either one these are the paths that changed between the commit the layer recorded for its parent and the parent's commit now. A move further down that the parent's own catch-up took in changes none of them. In order:
       1. **A recorded commit that is gone, or a scope that moved below.** When the commit the layer recorded for its parent can no longer be read (rewritten and pruned, or never fetched), or a scope file changed in the view below (one is among the moved paths, or the parent's scope digest differs from the one the layer recorded: which paths entered or left scope below cannot be read from the commits alone), the layer is built again over its chain, as when its chain changes shape (below), and the steps below do not run.
       2. **Which moved paths the layer holds.** Each moved path is compared with the layer's own content there: its commit's for a ref's layer, its folder's for the own layer (What a layer holds). A path whose own content differs from the view below now is held, or tombstoned when the layer does not have it; one equal to it is not held. So a path the layer held can **leave** it or **stay** in it, and a path it did not hold **enters** it when the layer did not move with its parent: a branch or folder not rebased keeps its own content where its parent's changed. A moved path the layer held neither before nor after is **inherited**: there the layer moved with its parent. The layer's **view before** at a moved path is its own rows where it held or tombstoned the path, and the view below at the recorded commit where it did not. Its **view after** is what the catch-up leaves there: the layer's own content at a path that enters, its rows at one that stays (a change to its own content since its last job is an own edit, synced as any other), and the view below now at one that leaves or is inherited. The two differ at every inherited path, and at a path that enters or leaves where the layer's own content changed since its last job (a rebase, or an edit not yet synced). Nothing is resolved before step 6, so every reference binds in the layer's view with every path in place.
       3. **Overrides from a moved path.** Every override whose reference starts in a moved path is dropped, whether it hides an edge below or a reference parked below, as one index's sync drops a file's outgoing edges and references when it extracts the file again.
       4. **Keys through the move.** Nodes are paired at each moved path as one index's sync pairs a file's nodes: the view below at the parent's recorded commit with the view below now, and the layer's view before with its view after. The target of each edge the layer's overrides hide that names a node in a moved path moves onto its pair below. The target of each edge the layer holds, from its paths or its overrides, into a moved path whose view before and after differ moves onto its pair in the view after. An edge that starts in a path that leaves is neither moved nor marked: step 5 removes it with the path. Where a node has no pair, the layer's edge goes back to its reference, or the override is dropped, and the reference is marked for step 6.
       5. **Paths that enter, stay or leave.** A path that enters is written from the layer's own content, or as a tombstone. For each path that enters or stays, its pairs are made again against the new view below, its hidden store and search totals are counted again, and an edge below into its nodes now without a pair has its reference marked for step 6. A path that leaves goes from the layer with its rows. The layer's definition delta and module configurations at these paths are made again against the new view below: every override whose parts of the reach all left is dropped, and the names and languages that entered or left are taken up in steps 7 and 8.
       6. **References, once every path is in place.** The references marked in steps 4 and 5, those in paths that entered, and those in the moved paths the layer does not hold now (inherited, or leaving) that its reach holds are resolved in the layer's view. Here and in steps 7 and 8, an override is written where a reference below binds otherwise than below, replacing any override the reference had, and none is kept where it binds the same. A path the layer holds or tombstones gives no reference below: its references are the layer's own.
       7. **Names whose definitions changed.** At each moved path, the layer's own references with a name whose definition differs between its view before and after are resolved again. So are the bound and parked references below, in paths the layer does not hold, that its reach holds, and the layer's overrides, with a name whose definition differs between the view below at the recorded commit and now, or that entered or left the layer's definition delta there (step 5). All within the sync's ceilings.
       8. **Module configurations that changed.** At each moved path, the layer's own references of a language whose configuration differs between its view before and after are resolved again. So are the bound and parked references below, in paths the layer does not hold, that its reach holds, and the layer's overrides, of a language whose configuration differs between the view below at the recorded commit and now, or that entered or left the layer there (step 5). All within the sync's ceilings.
       9. **A catch-up the move does not reach records the new revisions in one write** (rule 56) and does nothing else. The move does not reach the layer when every moved path is inherited, no key the layer holds names a node in a moved path (the targets of every edge it holds, from its paths or its overrides, and both ends of the edges its overrides hide), no override's reference starts in a moved path, no reference in a moved path is in the layer's reach, and no name whose definitions differ between the view below at the recorded commit and now (as the reach counts them, unpaired nodes included), and no language whose module configuration the move changed, is the name or language of one of the layer's own references or of a reference below that its reach holds. A move that changed no path in the view below never reaches it.
   - **Synthesis.** A layer's synthesized edges into and out of a path it holds replace those below. Synthesis is owed when the same changes on one index would owe it, as the fork's sync decides, or when the layer's own cut-short job left synthesis or references pending. What a layer below left pending never makes it owed.
   - **No mixed revisions.**
     - **Each index and each layer has an identity of its own** (Coord-store, 2026-12-20, #29666; Orc-Ting, #29670), made with its first content write and kept for its life (`content_epoch`). So a layer below that is deleted and built again reads as moved, even when its content counter (rule 56) reads the same. An index or layer made before identities has none until its next content write, and none matches none.
     - Each layer records the identity, content revision, commit and scope digest of each layer below it as it read them.
     - When any of them differs, a layer below has moved, and the layer is brought up to date before it answers.
     - If that does not finish within the call's time bound, the answer is guidance in place of entries (rule 53): it names the layer and says it is being brought up to date over a layer below that moved, and where rule 45 gives completeness, the reason is `not-run` (rule 46). The catch-up goes on, so a later call answers. The answer never comes from the layer as it stands, which would mix revisions, nor from the layers below alone, which would drop the folder's own changes.
   - **A ref that moves.** When ccvcslib's lineage shows a branch at a new commit, its layer is brought there in one job, once for every folder. It finds the paths to read again by comparing the blob ids at its new commit with those it recorded, so it never needs its old commit, and does for them what a layer's job does for its own edits.
     - When a layer's job finishes, the builder queues the catch-up of each layer above it that it holds (rule 2), without waiting for a call. A layer it does not hold catches up on its next open. It queues none for a layer whose last catch-up over the layer below as it now stands failed: that one waits for the next open or command (rule 10, A failed open or build is never queued again in a loop).
     - Ting learns of a move by watching the paths `lineage_watch_paths` names, and on each open.
   - **A chain that changes shape.** When a folder's lineage changes other than by a branch moving (a branch switch, a detached HEAD, a parent or trunk recorded anew), its own layer is built again over the new chain. A ref's layer whose parent changes is built again.
   - **A folder with no own layer gets one on its first call** (Orc-Ting, 2026-12-18, #28010). The call answers rule 39's note while it is built. Its build waits for any layer below it with no finished build, which is queued ahead of it on the same terms (rule 10).
     - **Indexing starts when a folder opens** (Bob, house rule 3, creator #27986): when an MCP session opens in a folder in version control, its own layer's build is queued at once.
     - A flat folder's cold build still waits for its first call.
   - **Scope files.** The files that set which paths a layer holds are the folder's `ccting.json`, its `.gitignore` files, its `info/exclude` files and git's `core.excludesFile`.
     - The root and each ref's layer take their scope from the scope files at their commit, plus the repository-wide ones (the shared git directory's `info/exclude` and `core.excludesFile`).
     - The own layer and a flat index take their scope from their folder, as the fork reads it: in a linked worktree, the `info/exclude` in the folder's own git directory (`<common>/worktrees/<name>/info/exclude`) applies to every listed file, tracked ones included, and the common git directory's applies when git lists the untracked files (fork 4fdda779 `src/extraction/index.ts:499-515`, `:567-571`, `:642-656`, `:1421`). A path the folder's scope puts out is a tombstone in its own layer, and a path its scope brings in is held.
     - A change to any of them made while nothing watched is seen by the next job on the layer, even when version control does not report it, as the fork's catch-up sees it by walking the tree again under the scope it reads afresh.
     - Each layer and each flat index records a digest of its scope with its revision, in the same write (rule 52). A scope file that version control reports when it changes, such as a nested `.gitignore`, may be left out of the digest. A job that finds the digest changed walks again under the new scope. One with no digest recorded, which includes every one made before the digest, reads as changed.
   - **Cleanup.**
     - When a folder is gone, its own layer and its record are removed.
     - A ref's layer that no known folder's chain names is removed by the maintenance window (rule 17).
     - Before a job rebuilds or removes a layer, the server closes every open folder whose chain holds it, as `uninit` does (rule 40), and no worker keeps a handle on it.
12. *(Removed, ADR 0150: no index is copied. A new folder's own layer is built over its chain.)*
13. *(Removed, ADR 0150: copies needed pinned sources. Ref layers follow their branches.)*

## Generic

14. **Nothing in CodeGraph is codeteam-specific.** codeteam supplies `--focus` from `CODETEAM_ZONE` and deploys the hook. The one exception is the session key of the tokens-saved record (rule 28).

## Maintenance

15. **The server runs a daily maintenance window.** It falls due once 24 hours have passed since the last one finished, and runs at the first moment after that when no client has made a call for 30 minutes; it also falls due at server start when the last one is more than 24 hours old. No wall-clock schedule: a machine asleep at night catches up when it wakes. If no 30-minute quiet spell comes within 48 hours of the last window, it runs anyway, still at the lowest priority (rule 16).
16. **Maintenance work goes through the builders, at the lowest priority:** behind every other job (rule 10). A maintenance job is a job on the layer or flat index it concerns (rule 9). The order is among jobs running or ready to run: a job waiting out its retry backoff is ahead of nothing until its retry falls due.
   - Maintenance is queued as one job per step, and the TRUNCATE step as one job per index, all at the lowest class.
   - A client call that needs a builder never queues behind maintenance. At most it waits for the one maintenance step that builder is already running.
   - Index work a step finds (a layer to bring current, rule 11) is queued as an ordinary sync job at its own class, not run inside maintenance.
17. **The work, in order:**
   - **The builder queue's done-row cleanup.** The builder keeps one cleanup function, and the window calls it. It deletes done rows only through QueueKit's own call for that, never behind the Kit's API. Where it is not wired to such a call, it deletes nothing and touches no Kit table, and done rows accumulate.
   - **A WAL TRUNCATE checkpoint on each layer and flat index**, own layers and the root and ref layers in the state folder alike (PersistenceKit `perform_maintenance`, stopped before VACUUM, as the WAL heal does).
   - **Removing the own layers of folders that are gone, and the ref layers no known folder's chain names** (the rule 11 cleanup, done ahead of need).
   - **No network call and no build-machine path.** Maintenance reaches nothing outside the machine, and the server reads no Kit checkout path recorded at build time. Noticing a new Moot release, so the `docs/MOOT-KIT-ISSUES.md` entries get rechecked (MISSION, "What it's built from"), is the team's work, not the server's.
18. **Each window leaves a record** in the server's state directory: when it ran, each step's result. A failed step is recorded and the window goes on to the next. Tool answers do not show it before parity (Done 1 compares them with the fork); after parity it is shown in status.

## Version control

19. **Ting reads version control and never writes it.** It makes no commit, no ref move, no checkout and no staging write in a user's repo.
   - **One seam.** Every version-control read in shipped code goes through one trait that names no version-control concept. Git is one implementation of it. Another can be added without touching the code that calls it.
   - **The seam is ccvcslib's trait** (MISSION, Done, item 9), and Ting asks it whatever it needs from version control. The questions include which revision a folder is at; which paths changed between two revisions (added, changed or deleted); which files are tracked; where the working copy's root is; and which shared store a working copy belongs to.
   - **Exempt:** test helpers that build real repos.
   - **The one write** into a repo's version-control folder is installing the fork's sync hook, which a user asks for. It lives on the git implementation only, outside the trait, and changes no history.

## Transport

20. **Sessions reach the one server over MCP streamable HTTP.** The server serves it on 127.0.0.1, on a fixed port recorded in its state folder, local only.
   - **The port is the lock.** On first use the server picks a free port on 127.0.0.1 and records it in `<state>/http-port`. It binds the recorded port first and holds it through shutdown. If the bind fails, it names the port and exits before touching the socket, builder or lease.
   - **Local only.** The server binds 127.0.0.1, never all interfaces. It refuses a request whose `Origin` header names a non-local origin, as the MCP transport spec requires against DNS rebinding.
   - **Sessions** follow streamable HTTP's own rules. The server issues `Mcp-Session-Id` at initialize, and a client's DELETE ends the session. A session the server no longer knows (after a restart) gets 404, and the client initializes again.
   - **One session's requests run side by side** on the server's socket, on `serve --mcp`'s stdio with its relay to the server (rule 22), and over HTTP across connections. There each request is answered as soon as its answer is ready, matched to it by its JSON-RPC id, so a slow call never holds up a quick one sent after it. On one HTTP connection the replies come back in the order its requests were sent, as HTTP/1.1 requires, so a client that wants calls side by side over HTTP sends them on separate connections. `initialize` is answered before any request after it is taken, and notifications are handled in the order they arrive. Each progress line goes out ahead of its own request's reply.
     - No lock on a session's state is held while an answer is built. An answer that depends on what the session was shown before (`explore`'s history) reads that history when it starts and records its own emission when it ends. Two answers that overlap may both build on the same history, and both are recorded.
     - The tokens-saved credit (rule 25) is the exception that stays exact: an answer checks which of its files the session has credited and records its new ones in one step, so a file is credited once per session however answers overlap.
21. **An HTTP session's MCP entry is `{"type": "http", "url": "http://127.0.0.1:<port>/mcp", "headers": {...}}`.** The launch settings (rules 4 and 5) and the tool list travel as headers, filled from the session's environment.
   - `Ccting-Launch-Dir: ${PWD}`.
   - `Ccting-Focus: <dir>,<dir>`, written only by a writer that has a focus (codeteam fills it from the zone, rule 14).
   - `Ccting-Tools: ${CCTING_MCP_TOOLS:-}`.
   - `Ccting-Session: ${CODETEAM_SESSION:-}`, the session key for tokens saved (rules 25 and 28). The `:-` default is there because Claude Code refuses a config that names an unset variable with no default.
   - Each header carries what `serve --mcp` carries for the same environment, so a session gets the same anchor, focus and tool list over either transport, and the same answers.
   - An HTTP entry can only reach a running server. Install uses the stdio relay (rule 22) to start it on demand.
22. **`serve --mcp` is the stdio relay.** It is one process, never a launcher plus a child. It finds the server or starts it; the server it starts is the detached machine server, not a child of the session.

## botLink

23. **`ccting botlink` is the one-shot command path** for agents that cannot hold an MCP connection, such as cloud sandbox agents.
   - It has four operations: `ping`, `list`, `call` and `rpc`.
   - It runs one process per MCP operation, and writes JSON on stdout only.
   - It writes nothing on stderr, even where rules 42 to 44 give other commands a stderr line. A failure, including a state directory that cannot be named and a server it can neither reach nor start, is `{"ok":false,"error":"<why>"}` on stdout, with exit 1.
   - It is local only: it talks to the one Ting server on the machine.
   - Given no socket and no URL, it finds or starts the machine server as every command does (rule 39). A socket or URL given to it is only reached, never started.
   - The binary invoked by the name `ccting-botLink` runs `botlink`, as `mootx01-botLink` runs mootx01's. The name is the command's, so it follows `ccting`, and it runs nothing else, so it is not a second name for the command. Install places no such link (`SPEC-install-2026-11-18.md`, item 4). The name is there for a caller that copies or links the binary under it.
   - It behaves as mootx01's botLink does (mootx01-ee `docs/specs/MOOTX01_BOTLINK_SPEC.md`, `apps/mootx01/rust/src/commands/botlink.rs`).

## Tokens saved

Ting counts as the Code Chi family does (Tao's `docs/spec/SPEC-savings.md`); these rules say where Ting differs. The line is off by default and gives the agent no instruction (Bob, 2026-12-10, creator #24773).

24. **When switched on (rule 27), every answer that replaces reading opens with a tokens-saved line.** That is every search, callers, node and explore answer, from the MCP tool and from the CLI command alike. The line is a plain output string, the answer's first, on one line, and asks nothing of the agent:

    `[ccting] saved ≈ N tokens (estimate)`

   - **Characters** are Unicode scalar values, not bytes. **Tokens** are characters / 4, rounded half up.
   - **X** is the tokens of the answer after the line (in JSON, the object without `saved`); **B** is rule 25's baseline. **N** = B − X, never below 0. **P** = N × 100 / B, rounded down; 0 when B is 0.
   - N in the line carries thousands commas; numbers in JSON are plain integers.
   - No line when the switch is off, when B is 0, or under `--json`; the line never appears inside JSON output.
25. **The baseline is the reading the answer replaced:** the files the agent would have read to get the answer.
   - They are the files that hold the answer's symbols, taken in the answer's rank order, at most 8 per call.
   - A file is credited once per session: a file already credited in this session, at the same content hash, adds nothing. With a session key (rule 28) the credited files are kept in `sessions/<key>.keys` in the state directory (rule 28); a key holding `/`, `\`, `:`, NUL or `..` is treated as no key. With no key, the session is the MCP session (its `Mcp-Session-Id`, or the `serve --mcp` process), held in the server's memory; a CLI command with no key is a session of its own. A keys file that cannot be read credits every file; one that cannot be written drops the new key, silently.
26. **JSON output carries the numbers in a `saved` object,** whatever the switch: `"saved": {"files": <count>, "baseline_chars", "output_chars", "baseline_tokens": B, "output_tokens": X, "tokens_saved": N, "percent": P}`.
27. **The switch is off by default.** The line prints when any of these is set: `savings_line = true` in `~/.config/ccting/config.toml` (under `$XDG_CONFIG_HOME` when that is set, `SPEC-install-2026-11-18.md` item 2); the environment variable `CCTING_TOKENS_SAVED=1` (for the CLI and `serve --mcp`); or a non-empty session key (rule 28), so codeteam's teams see it as before. `savings_line = false` in the file turns it off whatever else is set. The switch decides only whether the line prints: `saved` and the record (rule 28) never depend on it. A missing file or no home folder leaves the file's setting unset. A file that does not parse, or an unknown key, gives one stderr line (`ccting: ignoring ~/.config/ccting/config.toml: <why>`) and is treated as unset; it never changes an answer or an exit code. Over MCP the stderr line goes to the server's log, not the session.
28. **Ting always records its estimates.** Every call of a command or tool that rule 24 names appends one line, B 0 included, to `savings.jsonl` in the state directory: `CCTING_STATE_DIR` when it is set, otherwise `~/.local/state/ccting` (`SPEC-install-2026-11-18.md` item 2), so a test run that sets it never writes the user's log (folder made if missing), whatever the switch and with or without a session key: `{"time":"<UTC RFC 3339, seconds>","folder":"<the answer's project root, absolute>","verb":"<command or tool>","output_tokens":X,"baseline_tokens":B,"session":"<key, or empty>"}`.
   - The session key is `CODETEAM_SESSION` for the CLI and `serve --mcp`, and the `Ccting-Session` header over HTTP (rule 21). Unset or empty, the line records `"session":""`.
   - One write per line, on a file opened for append. A write failure is silent and changes nothing. A symlink at the log's path is never written through (on Windows, any reparse point).
   - The log is bounded at 16 MiB with one older file, `savings.jsonl.1`; keys files unchanged for 30 days are removed.
29. **The help text says what the number is:** an estimate of the reading the answer replaced, at characters / 4; it names the switch (rule 27) and the log. The installed skill text says the line may appear and what it means, and asks nothing of the agent.
30. **Against the fork.** The line is a deliberate difference from the fork. Parity runs set the off switch, and the JSON `saved` field is a known difference.
31. **`ccting stats` reports the recorded estimates** from `savings.jsonl` (and `savings.jsonl.1`): tokens saved over a period, per repository (`folder`) and in total. `--since <duration>` sets the period (`7d`, `24h`; default 7 days); `--json` prints `{"since", "repositories": [{"folder", "answers", "tokens_saved"}], "total": {"answers", "tokens_saved"}}`, where `tokens_saved` sums each line's B − X floored at 0. The text output says the figures are estimates: characters / 4 of the files an answer replaced reading (rule 25), less the answer itself. It works whatever the switch. No log, or nothing in the period, answers zeros, exit 0. A malformed log line is skipped.

## Answers for Xiu

The contract is `~/dev_docs/forge-design/charters/xiu/SPEC-ting-xiu.md` (MISSION, Done, item 11). These rules settle what it leaves open for Part A. Rules 57 to 64, at the end of this spec, settle Parts B and C.

32. **The command is `ccting`** (MISSION, "Names"), as the contract names it. Each answer the contract names is an MCP tool and a `ccting` command with `--json`.
   - **A file operand** (`symbols-in`, `parse-check`, `changed`, `module-path`, `imports`) is either a path relative to the index root, in the form ids (rule 34) and answers give paths, or an absolute path. Relative paths are read the same way from the command line and over MCP, whatever the command's working directory, so a path taken from an answer can always be passed back. The asker's working folder (rule 38) is its working copy, not its working directory.
33. **A file's `hash` is the SHA-256, lowercase hex, of its bytes on disk** when Ting read it for this answer.
   - `stale: true` means the index's copy of the file differs from the disk: the hash of the indexed content does not match the disk's, the index holds the file and it is gone from disk, or a file on disk that Ting indexes (not an ignored path, and in a language it parses) is not in the index, whether the asker named it (rule 35) or the answer reached it another way. Every file an answer marks `stale: true` is in its `staleFiles` (rule 53) and gives its completeness `stale` (rules 46 and 57). A file gone from disk has no bytes, so its hash is `null` (rule 63's path not on disk). `symbol` still answers a symbol in such a file as not found (rule 36).
   - **A path a sparse folder does not hold is never stale** (creator, 2026-12-18, #27622). It is left out, not gone from disk: a folder with layers below its own answers for it from those layers, and a folder with none leaves it out of its answers (rule 3). Its absence from the folder's disk marks nothing `stale: true` and lists nothing in `staleFiles`. Nor is it a change the index has not caught up with, so the checkpoint line's `pending` count never counts it (creator, 2026-12-18, #28585). A path the folder holds is judged as above.
   - A stale answer gives the disk hash, never the indexed one.
   - `start_byte` and `end_byte` are 0-based offsets into those same bytes, and `end_byte` is exclusive: the symbol's text is the bytes from `start_byte` up to, not including, `end_byte`. `start_line` and `end_line` are 1-based and both included.
34. **A symbol id is `<repo-relative path>::<qualified name>`, with the qualified name exactly as the index stores it.** For Python that is `pkg/mod.py::Class::method`. Xiu treats an id as opaque: it gets ids from Ting's answers and passes them back unchanged.
35. **A file the asker names that the index does not hold:**
   - if Ting indexes that kind of file, the answer is `stale: true` with the disk hash and no symbols;
   - if Ting does not index it (an ignored path, or a language it does not parse), the answer says so in plain words, with the disk hash and no symbols, and is not `stale`.
36. **`symbol` on a stale file catches the file up first,** as `changed` would (rule 38), and then answers from the new index. If the catch-up does not finish within the call's time bound, the answer is `stale: true` with the disk hash and no `source`: old lines are never returned as current. A symbol whose file is no longer on disk is not found, whether or not the catch-up has finished: no file holds it now.
37. **`parse-check` reports the grammar's own errors.** `parses: false` when the parse tree holds an error or a missing node, each given as `{line, col, message}`. `line` is 1-based and `col` is 0-based in UTF-16 units, as every position the index stores. A file the index still reads by its fallback walker can answer `parses: false`.
38. **`changed` answers `{accepted: [...], refused: [{path, reason}]}`.** A path outside the asker's working folder, or one Ting does not index, is refused with its reason in plain words. Every accepted path is re-read before Ting's next answer about it.
   - `changed` waits for the re-read no longer than the call's time bound (rule 36). A path is accepted once its re-read is queued on the builder. A path whose re-read is still running at the bound is accepted all the same: the re-read goes on after the answer, and the next answer about the path catches it up first (rules 36 and 57). The answer lists such a path in `staleFiles`, and its completeness gives `stale` (rule 57).

## The command line through the server

MISSION, Done, item 7: `ccting` sends each question to the one server, and no command opens an index itself.

39. **Every `ccting` command asks the one server.** A command starts the detached machine server only if the socket is absent or refuses connections and the port is free. If the socket is unreachable and the port is held, the command starts nothing.
   - **A held port** (server #27683). A command that has an HTTP form uses it; `botlink` is the only one (rule 23). Every other command is answered only through the socket (the bullets below). A Ting server that is still starting holds the port before it answers, so every command, `botlink` included, asks a holder that does not answer as a Ting server again, until it does or the 30-second bound to reach the server (rule 44) runs out. Once the holder answers as a Ting server, `botlink` uses HTTP at once, and every other command tries the socket again until it connects or the bound runs out. When the bound runs out, the command explains why it cannot connect.
   - A command whose output is an MCP tool's answer, exactly as the tool gives it, sends that tool's call. `explore` asks `explore`.
   - Every other command is answered by a server request on the CLI's own control connection. That includes a command that prints a tool's answer in its own form, such as `grep`, whose zero-hit note goes to stderr. These requests are not MCP tools and never appear in `tools/list`, so the tool list stays the fork's, under rule 0's names.
   - The server computes each answer and the command prints it. Each command keeps its output text and its exit codes as they are.
   - A command on a root whose first build is in progress, so that no finished index exists yet, gives the same building note the MCP tools give for that root, in place of `Ting not initialized` and with that answer's exit code. The root was initialized; it is not yet built. Every command answered on the control connection does this, not only `affected`, except `prompt-hook`, which never answers `Ting not initialized` and stays silent (rule 44).
     - The root is the one the command picks (the next bullet): a nested root whose first build is in progress gives the note, even under an indexed parent.
     - An index whose write count is 0 (rule 52) while a build holds it is a first build. So is a folder whose `init` the server accepted and whose first build, or its own layer's, is still queued, a root whose index no job has finished while rule 56's sync on it is queued, and a root whose index in an older store format waits for its rebuild (rule 56): the note then says it is queued and gives its place, the number of jobs waiting ahead of it on its builder, and for a cold build waiting for a slot, also the cold builds waiting for one ahead of it (rule 10). A job already running is not counted, so place 0 means no job waits ahead of it.
     - **A command asked for JSON** (`--json`, `-j`, and `context --format json`) gives the note as one JSON object on stdout, so a program reading it can tell that it must wait and ask again: `{"indexBuild": "building", "root": "<absolute root>", "message": "<the note>"}`, or for a queued first build `{"indexBuild": "queued", "root": "<absolute root>", "queuePlace": <N>, "message": "<the note>"}`. It exits 75 (`EX_TEMPFAIL`: try again later). The object names no state, since no index was read (rule 53). In text, the note and its exit code stay as above (creator, 2026-12-17, #27252).
     - `init` and `index`, while their job waits in the queue, print its place each time it changes, then the build's progress once it runs.
   - Each command answers from the index it picks today: the nearest index at or above its path; `blast` and `orphans` also keep their check for a nested repo. Every request a command sends, tool calls included, carries that choice to the server. The server's own choice for MCP sessions does not apply to it.
     - The choice includes the index folder's name, which `CCTING_DIR` sets in the command's own shell, read as the fork reads `CODEGRAPH_DIR`: a plain folder name, `.ccting` when it is invalid, and when it is unset the name picked for each root as the fork picks its own. That is `.ccting`, except for a root on a Windows drive under WSL, which gets `.ccting-wsl` when that folder exists or `.ccting` holds no index (fork 4fdda779 `src/directory.ts:95-127`). It travels as a field of the request, not as the server's environment, and an unset name travels as unset.
     - The server opens, and the builder writes, the index in that folder. Open indexes and builder holds are kept per root and folder, so one root's indexes under two folder names never share a handle, and rule 2's idle close applies to each on its own.
     - In a layered answer (rule 11), the name applies to the folder's own layer only. The root and ref layers are kept in the state folder (rule 11), whatever the name.
     - The file walk and the watcher for that index skip that folder, as the fork's skip the folder its own process names. `.ccting` and every `.ccting-*` folder are always skipped, and so are CodeGraph's `.codegraph` and `.codegraph-*`, which Ting never reads (rule 0).
     - A command has no launch directory of its own, so the index root it picked stands as one. Rule 4's anchor for its requests, control requests and tool calls alike, is the repo of that root, and the builder's hold on the root is asked under that anchor. A path at or below the root is never refused, one in a nested repo included, so a command answers wherever the fork's would.
40. **Index writes go to the builders through the server** (rule 9). `init`, `index`, `sync`, `checkpoint --fresh` and `uninit` ask the server, which queues the work on the builder and answers when it is done. The builder takes any root it is asked for. No command writes an index itself, not even as a fallback when the builder does not answer.
   - **No command waits without a builder job** (creator, 2026-12-18, #27641). A command waits only while a job it waits for is queued or running on a builder. When there is none, because the builder process did not take the job or is gone, the server queues the work again (rule 9) and the command answers at once with rule 39's building note, or its queued form with its place. It never hangs.
   - `init`'s index folder and its `.gitignore` are part of `init`, so the builder makes them. `init --force` discards nothing: as in the fork, it only overrides the refusal of an unsafe root, and a root already initialized answers that it is.
   - **`init` and `index` on a folder in version control** build its own layer (rule 11), and before it any layer of its chain with no finished build, and never queue a second build of one.
     - `index` builds the folder's own layer again from nothing, and every layer of its chain that has rule 56's incomplete mark or is in an older store format. A layer of the chain is one job, whichever folders ask for it: a second `index` asks for the job already queued or running and waits for it (rule 10).
     - While a build of the own layer is queued, as the folder's open queues one (rule 10), it is not their job: they answer at once with rule 39's queued note and its place, as any command on the folder does, and so ask for it, which moves it ahead of every queued job no caller has asked for (rule 10). While one runs, they wait for it. With none queued or running, `init` answers that the folder is initialized when its own layer is built and otherwise builds it. Each waits for the build it queues, as rule 39 says.
     - `uninit` on such a folder removes its own layer only.
   - `uninit` removes the index in the root and folder the command picked (rule 39). The server first closes its own handles on that index and opens none until the removal ends. The builder lets go of its hold on the root and removes the index. No command removes an index itself.
     - A root whose writer lock another live process holds, such as the builder of a server under another state directory, is not removed: `uninit` fails with the fork's message naming that process, as the fork does, and `--force` does not change that. The server never reaches into another server. That holder lets go when its index goes idle (rule 2), and it exits when idle or when its state directory is gone (rule 1), so a test that ran Ting under its own state directory stops that server, or runs `uninit` under the same state directory, before it removes its folder.
41. **`serve --mcp` never answers from an index it opens itself.** It reaches or starts the machine server (rule 22). If it cannot, each tool call is answered with an error that says why in plain words. Requests that read no index, such as `initialize`, `ping` and `tools/list`, are still answered, so the session sees its tools and gets the reason when it calls one.
42. **`CCTING_NO_DAEMON` changes nothing.** A command or `serve --mcp` that finds it set writes one line on stderr saying the variable is ignored, and goes on through the server. `prompt-hook` writes no such line (rule 44).
43. **A state directory that cannot be named** (for example a relative `CCTING_STATE_DIR`) is an error. Without it no command can find the server, so the command names the bad value on stderr and exits 1.
44. **A command that can neither reach nor start the server** says why on stderr and exits 1. There are two exceptions. `prompt-hook` prints nothing and exits 0, so the hook never stands in the way of a prompt. For the same reason, it writes no rule 42 line, and a state directory that cannot be named (rule 43) ends it in the same way: nothing printed, exit 0. `botlink` gives the reason as JSON on stdout and exits 1 (rule 23).
   - **Reaching the server has a bound.** A command, or `serve --mcp`, that must reach or start the server has a working server within 30 seconds (started, its hello answered, the index opened), or it fails as this rule says, with the reason. A job it then waits on, such as a first build or a catch-up, is not under this bound. A client waiting after the hello fails the same way when the server stops answering its pings.
   - **A server of another version.** A client that finds an older server running replaces it; one that finds a newer server leaves it running and does not use it. When it does not use it, or the replacement or the hello fails, it says `a ccting <server version> server is running for this state dir; this is <own version>; stop it with ccting daemon --stop` and fails as this rule says.
   - **Stopping when nothing runs.** `ccting daemon --stop` starts no server. When it finds a `server.pid` or `builder.pid` that names no live process, it removes the file, says `No Ting server running` and exits 0 (Orc-Ting #26865, Xiu #26863).
   - **A started server keeps none of the caller's handles.** A command that starts the server ends without leaving it any of the caller's handles, so a caller reading through a pipe sees end-of-file when the command ends.

## Absence: what an answer did not find

MISSION, Done, item 13. These rules add lines and fields to answers; they change no entry, so the entries still match the fork's (MISSION, Done, item 1: output text and JSON fields are not compared).

45. **Every `callers`, `impact`, `orphans` and `affected` answer says whether it is complete,** and so does every `references`, `reachable` and `orphaned-by` answer that answers its symbol, and every `inline-check` answer that lists call sites (rules 57 and 64). It is complete only when none of the reasons in rule 46 applies to it. Otherwise it may be missing edges, and it names each reason that applies, with the files, names or counts behind it. When the symbol argument of `references`, `reachable` or `orphaned-by` matches no symbol or several, the answer is rule 57's and nothing else: it lists no edges, so it carries no completeness, except rule 56's from an incomplete index.
   - In text: after the entries, and before the index lines (rule 53), one line: `Complete.` or `May be missing edges: <reason>; <reason>`. Each reason is its plain words from rule 46 followed by what it applies to (for example `3 unresolved references named parse`).
   - In JSON: `"completeness": {"complete": <bool>, "reasons": [{"kind": "<kind>", "detail": "<plain words>"}]}`.
   - The CLI command and the MCP tool give the same line and the same object.
   - A `--quiet` form, which prints only its entries for a pipe, writes them alone on stdout. Its completeness line, its `Stale:` and `Index:` lines (rule 53) and its uncertain marks (rule 49; one line `Reached only through uncertain edges: <entry>` per marked entry) go to stderr.
46. **The reasons an answer may be missing edges.** The list is closed; a new reason is a change to this rule.
   - `unresolved`: the index holds references that the resolver left unresolved under a name the answer asked about or passed through.
   - `name-only`: an edge in the answer was bound by name only (rule 50), so what the code names (a callee, an imported name, a function passed as a value or, for a type use rule 65 adds, the type) may be a same-named symbol elsewhere, or one the index does not hold.
   - `dynamic`: the answer asked about or passed through a method that dynamic dispatch can reach (a member of an interface, trait or protocol, a method a subclass can override, or any method in a dynamically typed language), and the index binds such a call only where it can see the receiver's type.
   - `not-indexed`: files that could hold a caller are not in the index: files that failed to parse or were read only by the fallback walker, files stored with their symbols missing that the fork's index health lists as needing a reindex (a grammar that did not load, a row left with no symbols; `getIndexHealth`'s `needsReindex`), files over the size limit, files in a language Ting does not parse, and paths a sparse folder with no base does not hold (rule 3). The detail gives their count.
     - **Only source files count** (Bob, 2026-12-10, ADR 0077). A source file is one whose extension GitHub Linguist lists under a language of type `programming`, or one Ting parses. A file Ting parses is a source file whatever its kind (`.yaml`, `.xml`, `.properties`: Ting reads edges from them), so one that fails to parse counts as `not-indexed`. Data, config, markup and prose files Ting does not parse (`.toml`, `.json`, `.lock`, `.md` and the like) hold no code edges, so they are never `not-indexed`, under any clause above, and never make an answer incomplete.
     - **Only what the index tried and failed to index counts** (Bob, 2026-12-10, ADR 0078). A path it was told to skip is never `not-indexed`: a file or folder ignored by Ting's built-in patterns, the repo's `.gitignore` or the exclude list counts as data, whatever its extension, and a folder ignored as a whole counts once. A repo that ignores a folder with real callers takes it out of its ignore list.
     - Data files and ignored paths are given instead as an informational count: in JSON `"completeness": {..., "dataFiles": <n>}`, left out when `0`. They are in the JSON only: no text line names them, so an answer with no other reason reads `Complete.`.
     - Files in a language Ting does not parse are both kinds: those discovery passed over for their extension, which are never stored, and those stored with no symbols because no extractor reads them. A file is counted once, whichever clause it falls under. A name with no extension (`Makefile`) or only a leading dot (`.env`) has no extension to pass over and is not counted, as the fork's tally leaves it out.
     - The counts of ignored paths and of files discovery passed over are those the last walk of the whole tree found: a cold build's, a whole-tree sync's, or a catch-up that walks the whole tree again (rule 11, Scope files). That pass writes them in its closing write, and writes `0` when it found none. A pass over some paths leaves them as they were.
     - In a layered index (rule 11), a layer's walk of its whole folder is such a walk when the folder holds the whole tree, and the layer writes its own counts. A sparse folder's walk covers only the paths it holds, so its layer writes none and removes any it wrote before, leaving them absent rather than `0`. A layer emptied for a rebuild loses its counts with its rows. A folder made sparse without a walk (a sparse-checkout change syncs as deletions) keeps its last counts until its next walk, as any pass over some paths does. An answer takes the counts from the topmost layer that holds them, or else from the layers below, whose walk also covers the paths a sparse folder leaves to it (rule 3). Files stored with failed parses or no symbols are counted from the index's own rows when the answer is given.
   - `stale`: a file the answer used differs on disk from the index (rule 53).
   - `cut-short`: a limit or a depth stopped the answer before it was finished, or the index changed while the answer was being read and the answer stopped at the rows it had read from one state (rule 54). The detail names the limit, or says that the index changed during the read.
     - When `callers` stopped at its limit, its `Showing N of M callers` line also says how to see the rest. Over MCP, whose limit is at most 100: `Showing N of M callers; pass limit: M to show all.` when M is 100 or less, and `Showing N of M callers; pass limit: 100 for the most (the CLI --limit M shows all).` when it is more. The CLI says `Showing N of M callers; pass --limit M to show all.` `callees` gives the same line with `callees` in place of `callers` (`Showing N of M callees; pass --limit M to show all.`). Every other list that stops at its limit says it the same way, M being that list's full count: a symbol's list in an answer with several definitions ends `- … +N more; pass limit: M to show all.` over MCP, with the same split at 100, and `- … +N more; pass --limit M to show all.` on the CLI. A list that did not stop at its limit gives no such line.
   - `incomplete-index`: the index's last build or sync did not finish (rule 56). The detail says so, says that a sync is finishing it, and, when the index holds references that wait for resolution, gives their count (`166,980 references wait for resolution`), so the asker knows how much of the answer may be missing.
   - `not-run`: the answer read the index but its query did not run, so it holds no entries; for example, the text search it needs cannot open. The detail says why.
47. **An empty answer says what was searched, never what exists.** An answer with no entries says, for example, `No callers found in the index`, then its completeness line. It never says that a symbol has no callers, is unused or is dead. `orphans` calls its entries symbols with no callers found.
48. **`affected` says what it measures.** Its text opens with the line `Tests reached through the code graph, not tests shown to cover the change.`, and its JSON carries `"basis": "graph-reachability"`. A test that reaches the change only by a path the graph cannot follow is not listed, and its completeness line says so where rule 46 gives a reason.

## Uncertainty: edges the index is not sure of

MISSION, Done, item 14.

49. **`explore`, `impact` and `affected` mark each low-confidence or name-only edge where it appears.** `suspects` keeps its own list too.
   - In text, the edge's line carries `[name only]`, `[low confidence <n>]`, or both.
   - In JSON, the edge carries `"confidence": <n>` and `"nameOnly": <bool>`.
   - In `impact` and `affected`, an entry reached only through marked edges is marked `[reached only through uncertain edges]` (JSON `"uncertainPath": true`).
   - `affected`'s JSON entries are plain paths, so its marked entries are listed again in `"uncertainTests": ["<path>"]`, beside `affectedTests`. It is left out when no entry is marked.
50. **Which edges are marked.** On a call edge, both tests are the ones `suspects` already uses (`crates/tool-support/src/queries_shared/is_candidate_edge.rs`; `crates/tool-suspects/src/suspects/edge_flags.rs`), so the marks and `suspects` never disagree. `suspects` lists call edges only, as the fork's does; the marks apply to edges of every kind.
   - **Name-only:** an edge the resolver bound by its target's name alone, with no import, qualified name or known type behind it (creator #27019). That is an edge of any kind but `contains` and `exports` bound by `fuzzy`; by `exact-match` or `function-ref` to a symbol in another file; or by `instance-method` below the declared-instance confidence. An `imports` edge bound by `exact-match` is one of them: the module the import names was not found, and nothing checked that the symbol bound is in it. A `references` edge rule 65 adds is judged as the call edge it comes with: it carries that edge's method and confidence, and the metadata `typeQualified: true`.
   - **Low-confidence:** an edge whose confidence is below 0.8, the fork's line for `suspects`. An edge with no confidence recorded counts as 1.
51. **What the confidence number means.** The resolver gives each edge a fixed score for the way it bound that edge. Every resolution method, and each case inside one, has its own value, the same as the fork's.
   - The score puts edges in order, from those bound by an import, a qualified name or a known type, down to those bound by a name alone.
   - It is not a probability, and it is not calibrated: 0.9 does not mean nine in ten such edges are right.
   - `docs/lanes/resolve.md` lists each value with the method and case that give it. Every tool's help that shows the number says, in one line, that it is a ranking of how the edge was bound and not a probability. Both land before or with the first answer that shows the number (rule 49).
   - The one measured statement about it is the correct-answers scorecard (MISSION, Done, item 12): for each band of the score, how many edges in the labelled set were right.

## Freshness: which index an answer came from

MISSION, Done, item 15.

52. **Each index has a state:** the version-control revision it records (rule 11), and its write count. The builder raises the write count by one in the same write as each cold build, sync, catch-up or move it finishes on that layer or index. A layered answer's state is the states of its layers, top layer first.
   - The count starts at 0. An index that has no count yet, including every index made before this rule, reads `write 0`. It is a count of finished jobs, not a time or a revision stamp.
   - A job that writes no row to a complete index has nothing to finish: the count and the rows stay as they were. Such a job may still record the revision it found, with the digest of the scope files it read (rule 11), in one write that sets no mark (rule 56). That changes the state's revision and leaves the count and the rows as they were. A job run on an index that is not complete finishes it even when it writes no row, and that finish raises the count and clears the mark (rule 56).
53. **Every answer names the state it came from.**
   - In text, the answer ends with `Index: <revision> write <count>`; a layered answer gives one such line per layer, top first.
   - In JSON: `"indexState": [{"folder": "<path>", "revision": "<revision>", "writes": <count>}]`, top layer first.
     - An answer whose JSON the fork gives as a bare array (`files -j`, `search -j`) gives one object instead. The array comes first, its entries unchanged, under a key that names them (`files`, `results`). Then come the fields these rules add, in their order: `completeness` only from an incomplete index (rule 56), `indexState`, `folderRevision` when rule 55 gives it, and `staleFiles` when a file it used is stale.
   - A layer that records no revision, or an empty one, gives `no revision` in its text line (`Index: no revision write <count>`) and `"revision": null` in JSON.
   - The answer lists each file it used that is stale: its content on disk differs from the index's copy, or it is gone from disk (rule 33). Every stale file is listed, none cut by a limit, by its path relative to the project root, as the answer's entries name files.
     - In text, one line `Stale: <path>` per file, after the completeness line (rule 45) and before the `Index:` lines.
     - In JSON: `"staleFiles": ["<path>"]`, after `indexState`. It is left out when no file the answer used is stale.
   - A text answer printed by the CLI whose zero-hit note goes to stderr (`grep`) writes its `Stale:` and `Index:` lines to stderr too, after the note, so stdout stays empty when nothing matched.
   - An answer that gives guidance in place of entries after it has read the index (the index is not caught up, or its query did not run) names its state like any other answer. In JSON it is one object, `{"message": "<the guidance>", "completeness": {...}, "indexState": [...], "staleFiles": [...]}`, with `completeness` only for the answers rule 45 names or from an incomplete index (rule 56), and `staleFiles` only when a file it used is stale. A refusal given before any index is read (arguments that do not parse, a base ref the checkout does not have) reads no state and names none.
54. **One answer reads one state.** Every row an answer uses from one index comes from the same state. A write the builder finishes while the answer is being read is not seen by that answer; the next answer sees it.
55. **Source and relationships come from the same state.** An answer that shows a file's source (`explore`, `node` with code, `symbol`) shows it as that state indexed it.
   - When the disk differs from the index for that file, the file is caught up first and then answered, as rule 36 does.
   - If the catch-up does not finish within the call's time bound, the answer leaves the file's source out and lists the file as stale. Lines read from disk are never shown beside relationships from an older state.
   - A folder whose revision has moved since the index recorded it (a branch switch or a checkout) is caught up first in the same way, and an answer that cannot wait names both revisions and lists the files that differ as stale.
     - The index's revision is in its `Index:` lines and `indexState` (rule 53). The folder's own revision is given beside them, and only on such an answer. The request decides which answers those are, not what it finds: every answer to `explore`, to `node` with `includeCode` or on a file without `symbolsOnly`, and to `symbol` that was read before the folder's catch-up finished, whatever it shows (entries, a miss, a file the index does not hold or cannot read, or guidance in place of entries, rule 53). In text, it is one line `Folder: <revision>` after the `Stale:` lines and right before the `Index:` lines, written wherever those lines go (rule 45's `--quiet` form, rule 53's `grep` case). In JSON, it is `"folderRevision": "<revision>"` right after `indexState`.
     - The revision is written as rule 53 writes one: a folder with none gives `Folder: no revision` and `null`. A folder has none when its revision cannot be read or is empty (an unborn branch, a folder no longer in a repository). Such a folder has moved when the index records a revision, and has not moved when the index records none either. It is the revision of the folder the answer was asked for, given once, in a layered answer too.
56. **A build or sync cut short is never shown as finished.** A cold build, sync, catch-up or move that stops before it finishes (killed, crashed, or the machine lost power) leaves the index at its last finished state, or marks the index incomplete.
   - A job that can be cut short partway sets the incomplete mark in its first write. It clears the mark in the same write that raises the write count (rule 52), so a job that stops leaves the mark set.
   - A write may come before the mark only if a job stopped right after it would still leave the index at its last finished state, with nothing the next job needs to see lost. A row written or removed never qualifies, nor does a change to the recorded revision or scope digest (rule 11) in a job that writes or removes rows.
   - A job that writes no row to a complete index (rule 52) records the revision and scope digest it found in one write, which sets no mark and leaves the count as it was. The job has found that the rows already match that revision and scope. Stopped before the write, it leaves the last finished state; stopped after it, it leaves the same rows under the revision and scope they match.
   - An index made before this rule, or one no job has finished, has neither a count nor a mark, so nothing shows whether its last job finished. It is not read as complete: the first time it is opened, one sync is queued on it. Until that sync finishes, one no job has finished is a first build, whose answers give the building note (rule 39), and one made before this rule gives `incomplete-index`.
   - **An index in an older store format is deleted on first access and rebuilt** (Bob, 2026-12-17, creator #27177: "when Ting opens an index whose format is older than its own, it deletes it on that first access and rebuilds. A folder registered as an overlay rebuilds only its layer over its base; anything else gets a full rebuild. No error, no migration, no disk sweep, and the same for anyone running Ting."). Until the rebuild finishes it is a first build, so answers give the building note (rule 39). Under rule 11 each layer is an index in this sense (ADR 0150): a layer in an older store format is deleted on its first access and rebuilt over its chain, the root and a ref's layer once for every folder that reads them, and a flat folder's index whole. Rule 11's layout is store format 14, so every index made before it is rebuilt this way once. Format 13 was never released, and rule 75's flag rides format 14 when it lands, so 1.2.0 asks one rebuild.
     - **What format 14 records** (ADR 0150). Each layer is a store of its own (rule 11, Where layers come from), and it records what rule 11 says it holds: its own identity; the rows of the paths it holds, with each held path's blob id at its commit for the root and a ref's layer; its tombstones; its node pairs, each with the node's id below; its overrides, each an edge or a parked reference, with the key in the view below of the edge or reference it hides and every part of the reach that holds it; the identity, content revision, commit and scope digest of each layer below it; and its search index, with its totals and the totals of the rows it hides below. A bound edge keeps the name its reference was written with, indexed as an unresolved reference's name is, so a layer finds the bound references below by name (rule 11, What a layer resolves again). The folder of a root or a ref's layer is named from the repository's shared git directory and the branch, and records both. The tables and their names are store's.
     - **A rebuild that did not finish is still owed** (Orc-Ting, 2026-12-19, #29343, server #29341). An index deleted for its rebuild, whose rebuild is neither queued nor running because the process running it ended first, is owed that rebuild, as any job that did not finish is (rule 10). The next open of the folder, or command on it, other than `status` (below), queues the rebuild once for that call and answers rule 39's queued note. It never answers `Ting not initialized`: the folder was initialized, and Ting deleted its index.
     - A rebuild follows the folder's chain as it stands when the rebuild's job starts (rule 11).
     - `status` on an index in a newer store format does not open it: it fails, naming the index's format, this binary's format and `run ccting index to rebuild` (Orc-Ting #26836, creator #26830), as `index store format <n> is newer than this binary's <m>: run ccting index to rebuild`. On a current index it prints the format beside the rest.
       - **The format is one line and two keys** (Orc-Ting, 2026-12-19, #28884). The line is `Format:  <n>`, and on an index in an older store format `Format:  <n> (this binary <m>)`, beside the older-format line below. In JSON the `"index"` object gives `storeFormat`, the index's, and `currentStoreFormat`, this binary's, as it gives the extraction versions.
     - **`status` is not a first access** (Orc-Ting, 2026-12-18, #27904). On an index in an older store format, a flat index or a layer, it reads the format and nothing else, so it deletes, opens and queues nothing (rule 10: `status` never queues). Beside the format it says `older format: rebuilt on the next open`, and in JSON `"indexJob": "olderFormat"`. Once an open has queued the rebuild, the line is `older format: rebuild queued, place <N>`, with rule 39's place, and the JSON adds `"queuePlace": <N>`. It gives no counts and never says the index is up to date. On a folder in version control it gives `layerBuild` (rule 10) only while a build of its own layer is queued, running or failed.
   - An answer from an incomplete index names its state and gives `incomplete-index` (rule 46). Every answer does, whether or not rule 45 names it.
     - An answer rule 45 names gives it among its reasons.
     - Any other answer gives it in rule 45's completeness line and object, holding that reason alone, in the places rule 45 gives them. From a complete index it gives neither, and it never prints `Complete.`.
     - `status` never says an incomplete index is up to date.
   - The next build or sync on that index finishes the work or starts it again.
     - **Nobody has to run it.** An index found with its mark set, or holding references that a cut-short job left waiting for resolution (the count `status` gives), gets one sync queued on it by itself: when the builder starts and holds it again, and when the index is first opened. Until that sync finishes, the index is incomplete and its answers say so (rule 46). `status` says the sync is queued or running instead of asking the user to run one, in JSON `"indexSync": {"state": "queued", "queuePlace": <N>}`, with rule 39's place, or `{"state": "running"}`.
   - **The search index finishes with the job.** A job finishes (clears the mark and raises the count) only after its search index (`ccting-search.db`) holds the job's rows, and the search index is stamped with the index's content counter for the rows it holds. The content counter (`Store::content_revision`) moves with each committed write that changes a row of the index and with nothing else, so a job that writes no row (rule 52) leaves it, and the stamp, as they were. It is not rule 52's write count. A search index whose stamp does not equal the index's content counter, or that has no stamp, is never read beside it (rule 54): text search falls back as it does when the search index cannot open, until a job rebuilds it. The next job on the index does: it sets the stale search index aside, does its index work, then rebuilds the search index from the index's rows and stamps it before it finishes.
     - A search index that fails to update does not hold the finish back: the job finishes, says so in a warning, and leaves the search index to that fallback and rebuild. The graph's rows are complete, and an index whose search index keeps failing is never left incomplete for it.
     - **`status` does not open the search index** (Orc-Ting, 2026-12-18, #28645). As a command or a tool, its `Backend` line (`backend` in JSON) says only whether the search index file is there, never whether text search will read it. The search index opens on the first search, so a stale or unreadable one is found there: text search falls back as above until the next job rebuilds it.
   - MISSION, Done, item 15 names the tests: an edit made while a query runs, a branch switch, a sibling copy, and a build or sync killed partway.

## Answers for Xiu: Parts B and C

MISSION, Done, item 11. These rules settle what the contract (`SPEC-ting-xiu.md`) leaves open for Parts B and C. Where the contract says what to answer, these rules say how Ting decides it, from rules the code already keeps: the fork's `orphans` (`crates/tool-orphans/src/orphans/`), rule 50's name-only test, and the resolver's own reading of modules and imports.

57. **What every Part B and C answer shares.**
   - **Names.** Each answer is a `ccting` command named as the contract names it (`references`, `reachable`, `orphaned-by`, `module-path`, `imports`, `inline-check`) and an MCP tool named with the same word and `_` for `-` (`references`, `orphaned_by`, ...; rule 0). Part A's tools are named the same way: `symbol`, `symbols_in`, `parse_check`, `changed`. These ten tools are the one addition to the fork's tool list that rule 39 otherwise keeps unchanged.
   - **The JSON is the contract.** Without `--json` the command prints the same facts as lines, followed by the lines rules 45 and 53 give. Part A's four commands (`symbol`, `symbols-in`, `parse-check`, `changed`) print the same way, so that every Xiu command reads alike. `symbol` prints its source as the file's lines, not as an escaped string.
   - **A symbol argument** is an id (rule 34) or a name, and is looked up as `symbol` looks it up. A name that matches several symbols answers only `candidates[]`, as `symbol` does. One that matches none answers `{"candidates": [], "not_found": "<plain words>"}`. Neither is an error.
   - **Files and hashes.** Each answer that names files carries `"files": [{"file": "<path>", "hash": "<disk hash>", "stale": <bool>}]`, one entry for each file it names, in path order (rule 33's hash and `stale`). Only an answer that reads a file's bytes carries `files`: an answer about a path not on disk carries its own `"hash": null` (rules 62 and 63) and no `files`.
     - A file whose disk differs from the index is caught up first, as rule 36 does.
     - A file still stale after the call's time bound is listed with `stale: true` and its disk hash, and the answer's completeness gives `stale` (rule 46).
     - `references` leaves out a stale file's places, because their lines may no longer be right, and `inline-check` leaves out its call sites. `reachable` and `orphaned-by` keep their entries.
   - **Completeness.** `references`, `reachable` and `orphaned-by` say whether they are complete when they answer their symbol, as rule 45 says and with rule 46's reasons, and so does `inline-check` when it lists call sites. A place, a caller, an orphan or a call site the index cannot see is what they may be missing. Every other Part A, B or C answer carries a completeness only from an incomplete index (rule 56), or when a file it names is still stale after the time bound: then its completeness gives `stale`, with `staleFiles` from the files the answer used (rule 53).
   - **State.** Every answer names its index state (rule 53).
   - **Languages.** `module-path`, `imports` and `inline-check` answer for Rust and Python. For any other language they answer `{"unsupported": "not supported for <language> yet"}`, so that Xiu can pass the words on. Part B's three answers work for every language Ting indexes.
58. **Which functions are tests.** A function or method is a test when `orphans`' test rule says so (fork `orphans.ts` `isTest`; `crates/tool-orphans/src/orphans/is_test.rs`):
   - its file is a test file (rule 68: declared, or by its path);
   - its name or its attribute marks it as a test (`test_foo`, `testFoo`, `TestFoo`; Rust `#[test]` and its kin; Swift `@Test`);
   - it sits inside a symbol that is marked that way;
   - or, in Rust, it sits inside a `#[cfg(test)]` module.
59. **`references <id>` (B1) answers every place where the symbol's own name is written:** `{"id", "places": [...], "files": [...], "completeness"}`.
   - **Each place** is `{file, line, col, end_col, kind, verified}`.
     - `line` is 1-based. `col` and `end_col` are 0-based, in UTF-16 units, as rule 37 gives positions, and they bound the name itself, so that replacing that span renames it there.
     - Two references at one position are one place.
   - **`definition`:** the name in the symbol's own declaration.
   - **`import`:** an `imports` edge into the symbol: the import statement that names it.
   - **`use`:** every other edge into the symbol, except `contains` and `exports`, which are never uses (as `orphans` counts uses). This includes calls, type uses, `extends`, `implements`, `overrides`, `decorates` and instantiations. In Rust, an `impl` header that names a type (`impl Foo`, `impl Trait for Foo`) is a `use` place of that type.
   - **The span.** A reference's position is where the index recorded it. That position can be the start of a longer path or receiver (`a::b::name`, `obj.name(...)`). The place is the symbol's name as written at or after that position on the same line.
   - **When the name cannot be pinned down,** the place has `verified: false`. That covers a recorded line where the name cannot be found, and an edge recorded with no line. For an edge with no line, each place where the name is written as a whole identifier in code (not in a comment or a string) inside the using symbol's lines becomes a place.
   - **An alias.** A use through an alias writes the alias, not the name (`use a::B as C`, `from m import b as c`). The import that binds the alias is a place; the alias's own uses are not.
   - **`verified`** is false for a place whose edge is a guess by `orphans`' guess rule (`crates/tool-orphans/src/orphans/is_guess.rs`). For a call edge, and a type use rule 65 adds with one, that is rule 50's name-only test. Every other place is `verified: true`.
   - **`test-name`:** the name of a test (rule 58) that holds a verified place of the symbol inside its own lines, when the test's name contains the symbol's name as a whole word. Such a place is `verified: true`.
     - The span is the symbol's name inside the test's name, so that `test_get` becomes `test_fetch`.
     - **A whole word** is the symbol's name exactly, with the same case, with neither a letter nor a digit right before it or right after it. `_` and the ends of the name are boundaries; a change of case is not one. So `test_get` and `get_returns_none` contain `get`, while `test_getter` does not; `test_Get` contains `Get`, while `GetUser`, `test_GetUser` and `TestGet` do not.
   - **Not places:** a reference the resolver left unresolved under the same name. It is counted in the completeness as `unresolved` (rule 46).
60. **`reachable <id>` (B2) answers who reaches the symbol:** `{"id", "reached", "by": [...], "from_outside", "files", "completeness"}`.
   - **`by`** has one entry `{id, file, line, kind}` per use that `orphans` counts (`crates/tool-orphans/src/orphans/counted_uses.rs`). That is every edge into the symbol except `contains` and `exports`, and except uses from inside the symbol's own lines. A guessed use is counted too: a same-named symbol may own it, and the completeness gives `name-only`.
     - `id` is the id of the innermost symbol that holds the use. It is `null` for a use at file level, such as an import or module-level code.
     - `line` is the line the index recorded, or the using symbol's first line when it recorded none.
     - `kind` is `test` when the using symbol is a test (rule 58), or when the use is at file level in a test file. Otherwise it is `call` for a `calls` or `instantiates` edge, and `reference` for any other edge.
   - **Reached with no caller in the index.** These are the symbols `orphans` never reports (`crates/tool-orphans/src/orphans/classify.rs`).
     - An entry point (`is_entry.rs`), such as `main` or a Python dunder method, is reached from outside: the runtime calls it.
     - An implementation (`member_check.rs`) of an interface, trait or protocol member is reached. When the member is in the index, `by` also names that member, with kind `reference`. When it is not in the index, as with Rust's `Display::fmt`, the caller is outside and `from_outside` is true.
     - A constructor of a type that is used is reached, and `by` also lists that type's instantiations, each as a use above.
   - **`reached`** is true when `by` has an entry or one of those rules applies.
   - **`from_outside`** is true when one of these holds:
     - a use sits in a path the asker's folder does not hold and the layers below answer for (rule 11). That is outside the asker's working folder.
     - the asker's folder is sparse with no base (rule 3). A caller in a path it does not hold cannot be ruled out.
     - a use crosses a workspace boundary Ting knows: it sits in another Cargo crate of the crate graph the Rust resolver reads, or in another package of the workspace the JavaScript resolver reads (`workspaces`, `pnpm-workspace.yaml`, ohpm). Ting knows no other boundary. A file's unit is the deepest folder holding it that is a crate's folder or a package's folder, whatever the file's language; a file in none is in no unit, and a use from no unit into one, or the other way, crosses.
     - the symbol is an entry point, or an implementation of a member outside the index, as above.
   - **Visibility alone is not reach.** A `pub` or exported symbol with no use in the index is not reached, and not reached from outside. Ting has no record of callers outside the repository.
61. **`orphaned-by <id>...` (B3) answers which further symbols the set would leave unreached:** `{"ids": [...], "orphaned": [{id, name, kind, file, start_line, end_line}], "files", "completeness"}`.
   - The set, and every symbol inside a set member's lines, counts as deleted. A symbol is orphaned by the set when all of these hold:
     - it is not in the set and not inside it;
     - `orphans` counts at least one use of it, and every such use lies inside the set;
     - `orphans` would not exclude it as a test, an entry point, an implementation or a constructor of a type still used;
     - `orphans` would not call it guessed once the set is gone. That means no counted use outside the set is a guess, no failed reference outside the set names it, and no text outside the set and its own lines mentions it.
   - It is one step. Xiu repeats it until the set stops growing.
   - Each argument is looked up as rule 57 says. An argument that matches no symbol, or several, gives that `not_found` or `candidates` answer, and nothing else is answered.
62. **`module-path <file> <language>` (C1) answers how other files name that file's items:** `{"file", "hash", "language", "module_path", ...}`.
   - **Rust.** `module_path` is the file's module path from its crate root, written `crate::a::b`, as the Rust resolver walks the crate's `mod` declarations (`crates/resolve/src/rust/modules/`). A crate root's path is `crate`.
     - `"crate"` is the name other crates write for it: the `[lib]` target's `name` when the manifest sets one, else the package name with `-` as `_`, as Cargo names the library crate. It is `null` when the file's crate root is not the package's library root: a file in a binary's, an example's, a test's or a bench's module tree, which no other crate can name. The resolver names crates as Cargo does when it binds `use <crate>::...` across crates:
       - A crate is named by that same name, and only by it: when the `[lib]` name differs, the package-derived spelling does not resolve.
       - A dependent names a dependency by its key in `[dependencies]` when the dependency is renamed (`package = ...`); else by the dependency's own `[lib]` name when its manifest is on disk; else (a registry dependency with no manifest on disk) by its package name with `-` as `_`.
       - A change to a manifest's `[lib]` name is a change to its module configuration: the files that depend on it are resolved again, as any other such manifest change does.
     - `"parent"` is the file whose `mod` declaration makes it a module, or `null` for a crate root.
   - **Python.** `module_path` is the file's path made dotted below the longest root that holds it, out of the roots the resolver's module index reads (`resolve_base::import_path::PythonModuleIndex`, its project and local roots), such as `pkg.mod`. A package's `__init__.py` gives the package's name.
   - **A path not yet on disk** is answered as the module it would be once created, with `"hash": null`, by the same rules. For Rust, `parent` names the file where its `mod` declaration goes. In the crate root's own folder that is the crate root (`src/lib.rs`, or the root the resolver gives the file, such as `src/main.rs`). Below it, it is `<dir>/mod.rs` or `<dir>.rs`, whichever exists, and `<dir>.rs` when neither does. Xiu creates new files this way (its acceptance item A20).
   - **No module path.** A file with no module path, such as a Rust file no `mod` declaration reaches, answers `"module_path": null` and `not_found` in plain words.
   - `<language>` is Ting's name for the language (`rust`, `python`). A file that is on disk and that the index reads as another language answers `not_found` in plain words.
63. **`imports <file>` (C2) answers each import statement in the file, at any depth:** `{"file", "hash", "stale", "imports": [{line, text, names, from}]}`. A stale file past the time bound answers as rule 36 does, with no imports.
   - `line` is the statement's first line, and `text` is the whole statement as written, across lines.
   - `from` and `names` are as written: Ting does not resolve them. Spaces and line breaks inside a path or name are dropped, except the spaces around `as`.
   - **A path not on disk** inside the index root has no bytes, so it answers `"hash": null` and `"imports": []`.
     - Its language is the one the index would give it from its path. A language other than Rust and Python answers rule 57's `unsupported`, and a path Ting does not index answers rule 35's plain words with `"hash": null`.
     - A path the index held when the call began is caught up first (rule 57): `stale: false` once the catch-up removes its record, `stale: true` if the record outlasts the time bound (rule 33).
   - **Rust** (`use` and `extern crate`, `pub` or not):
     - `from` is the path before the last segment or the brace group, and is empty when there is none.
     - `names` lists each path below `from`, with nested groups flattened. For example, `use a::{b::C, d::{E, F as G}, self}` gives `from: "a"` and `names: ["b::C", "d::E", "d::F as G", "self"]`, and `use regex;` gives `from: ""` and `names: ["regex"]`.
     - A glob is `*`.
   - **Python:**
     - `from x import a, b as c` gives `from: "x"` (relative dots kept, as in `..pkg`) and `names: ["a", "b as c"]`.
     - `import a.b, c as d` gives `from: null` and `names: ["a.b", "c as d"]`.
     - A glob is `*`.
64. **`inline-check <id>` (C3) answers whether a function or method can be inlined.** Any other kind of symbol answers `unsupported` in plain words. A stale file past the time bound answers `stale: true` with its disk hash and nothing more (rule 36).
   - **`inlinable: true`** gives `body` and `params`.
     - `body` is the one expression the function returns, or its one expression statement, as written, without `return` and without a trailing `;`.
     - `params` lists each parameter in order as `{name, text}`. `name` is the name it binds: `self` and Python's `cls` included, and `null` for a Rust pattern. `text` is the parameter as written, with any type or default.
   - **`inlinable: false`** gives `reason`, the first that applies, in the contract's order.
     1. `defer`: the function is `async`.
        - Rust: the body binds a name with `let`, at any depth (the value then drops at a point inlining would move), or invokes a macro whose last path segment is `defer`.
        - Python: the body yields (a generator), or holds a `try` with `finally`, or a `with` or `async with`.
     2. `spawn`: the body calls a function or macro whose last path segment is one of these:
        - Rust: `spawn`, `spawn_blocking`, `spawn_local`, `scope`;
        - Python: `Thread`, `Process`, `Timer`, `start_new_thread`, `create_task`, `ensure_future`, `run_in_executor`, `submit`, `spawn`.
     3. `captures`: the function is declared inside another function or method, and its body reads a name that the enclosing one binds (a parameter or a local). Python's `nonlocal` also counts, and so does `global` in any function, nested or not.
     4. `multi-return`: the body returns from more than one place, or returns several values.
        - More than one place: a `return` inside the expression (other than the leading one), Rust's `?`, or a Python `return` inside a compound statement.
        - Several values: a tuple, Rust `(a, b)`, Python `a, b` or `(a, b)`.
     5. `side-effect-arg`: a call site passes an argument with side effects.
        - An argument has none when it is a literal, a name or path, a field, attribute, index or subscript of one, a borrow of one (`&x`, `&mut x`), or an operator applied to these. Rust's `()` and Python's `...`, `None`, `True` and `False` are literals.
        - A Python splat (`*xs`, `**kw`) or keyword argument (`k=v`) has side effects only when the expression it holds does.
        - Anything else has side effects: a call, a method or macro call, `await`, an assignment (Python's `:=` too), `yield`, a closure or lambda.
        - A call site whose arguments cannot be read counts as passing one with side effects. That is a place where the name cannot be found on its line, where no argument list follows the name as written, or where the argument list holds a parse error.
     6. `not-single-statement`: the body is not exactly one statement or expression, or its one statement is not an expression, so there is no `body` to give. A Python docstring that opens the body is not counted. A Rust tail expression, or one statement ending in `;`, is one statement.
        - Not expressions: Python's `pass`, `raise`, `assert`, `del`, `import`, `global` and `nonlocal`, its assignments (`x = 1`, `x += 1`, `x: int = 1`) and its compound statements (`if`, `for`, `while`, `try`, `match`); a Rust `let` or an item declared in the body; and a bare `return` in either language. Where an earlier reason also applies, it is the one given: `let` answers `defer`, and `global` and `nonlocal` answer `captures`.
        - In Rust, `if`, `match`, `loop`, `while`, `for` and a block are expressions.
   - **`call_sites`.** Both answers list the function's call sites, beside `files` and the completeness rule 45 gives. They are B1's `use` places that come from `calls` edges, each with `"side_effects": <bool>`, true when the call site passes an argument with side effects (reason 5). In an `inlinable: true` answer every call site has `side_effects: false`, since reason 5 would apply otherwise.

## Edges beyond the fork's

65. **A call written through a type's name is also a use of that type** (Bob, 2026-12-11, creator #25845). When the resolver binds a call written as a type's name, then a member (Swift `Type.member()`, Rust `Type::f()`, Python `Class.method()`), it records the fork's `calls` edge to the member and also a `references` edge from the calling symbol to the type, at the position of the type's name.
   - So `references` (rule 59) gives the type's name there as a `use` place, and `reachable` (rule 60), `orphaned-by` and `orphans` count it as a use of the type.
   - The `references` edge carries the confidence of the `calls` edge it comes with (rule 51), so a name-only call gives a type use that is marked and counted the same way (rules 49 and 50).
   - Only a written type name counts. `Self::f()`, `self.f()`, `cls.f()` and a call on a value (`obj.f()`) name no type and add no edge. A call the resolver left unresolved adds none either, and stays `unresolved` (rule 46).
   - **Against the fork.** The fork links only the member: Swift members declared on the type get no type edge, and Rust `Limits::new()` links `new`, never `Limits` (fork test #2328). This is a deliberate difference and a row in parity's known differences.

## Answers for Xiu: comments (accepted, not built)

66. **`comments <file>` (D1) answers every comment in the file, so Xiu can strip comments across a codebase** (Bob, 2026-12-11, creator #25768). Accepted, not built: no lane builds it until an order names it.
   - The answer is `{"file", "hash", "stale", "comments": [{start_byte, end_byte, start_line, end_line, kind, directive, licence_header}]}`. It follows rule 57 as a Part C answer does: the command `ccting comments <file>`, the MCP tool `comments` (an eleventh tool beside rule 57's ten, once built), its file argument read as rule 63 reads one, and its state and completeness. A stale file past the time bound answers as rule 63 does, with no comments.
   - The spans come from the parser Ting indexes the file with, the one `parse-check` uses: every comment node the grammar gives, in file order. `start_byte` and `end_byte` are byte offsets into the file as Ting read it, end exclusive, and cover the whole comment, its markers included.
   - **`kind`** is `doc` for a documentation comment as its language writes one (Rust `///`, `//!`, `/** */`; Swift `///`; Java, Kotlin and JavaScript `/** */`), `block` for any other comment with an opening and a closing marker, and `line` for one that runs to the end of its line. A Python docstring is a string, not a comment, and is not listed.
   - **`directive`** is true for a comment a program reads: a `#!` first line, a source encoding line (`# -*- coding: ... -*-`), a build or compiler line (`//go:build`, `// +build`, `//go:generate`), and a tool's suppression or pragma (`eslint-`, `@ts-`, `noqa`, `type: ignore`, `pylint:`, `rubocop:`, `NOLINT`, `swiftlint:`, `clang-format`, `prettier-ignore`). The list is one table in the code, and a marker found missing is added there.
   - **`licence_header`** is true for each comment in the first run of comments in the file (after a `#!` or encoding line, with only blank lines between them) when that run names a licence or a copyright: `SPDX-License-Identifier`, `Copyright`, `(c)` or `License`, in any case.

## A unit's interface, from the index (accepted, not built)

67. **`ccting interface <unit>...` prints the public surface of the units named, from the index** (Bob, 2026-12-11, creator #26002: one written document per repo; a zone's promises are sections of its SPEC, and its names and signatures are generated). Accepted, not built: no lane builds it until an order names it, after 1.0.0.
   - **A unit** is a crate or package as rule 60 reads them (a crate's folder, a package's folder), named by its name or its folder. A zone is given as the units it owns, several at once; "other units" below are those not named.
   - **Public items.** Every item the unit exposes, with its signature as written (the declaration's text up to its body), grouped by module, in path order:
     - Rust: `pub`, but not `pub(crate)`, `pub(super)` or `pub(in ...)`, and reachable from the crate root;
     - Swift: `public` or `open`;
     - Python: a module-level name with no leading underscore, or one listed in the module's `__all__` when it has one.
     - Other languages answer `{"unsupported": "not supported for <language> yet"}` for their units, as rule 57's languages do.
   - **Who relies on each item.** For each public item, the uses from other units, from the same edges `reachable` counts (rule 60), each with its file and line. A public item no other unit uses is listed as a candidate to narrow.
   - **Spec sections.** When the repo's SPEC sections carry stable ids (a `{#<id>}` at the end of a heading or of a rule's bold lead), each item names the section whose text names it in backticks. The answer also lists the public items no section names, and the sections that name an item the unit no longer has.
   - **What it cannot see.** Items a macro or a build script makes are not in the index. The answer names each file and macro call it passed over for that reason, and gives its completeness as rule 45 does, with rule 46's reasons, rather than leaving them out silently.
   - **Deterministic.** The same index gives the same output, byte for byte, so the difference between two runs is exactly the interface change. `--diff <base> <head>` gives that difference directly, from the indexes of the two revisions (rule 11's copies or layers).
   - **Nothing is committed per change.** The docs pipeline writes the output to a file marked generated, at release only.

## Test files that declare themselves

68. **A file that declares itself a test is a test file, at the level it names** (Bob, 2026-12-15).
    - The declaration is one comment line, in the language's own comment form, among the comments that come before
      the file's first line of code: `codechi:test <level>`. `<level>` is one word of lowercase letters, digits and
      hyphens. The first such line counts.
    - Ting records the declaration and the level with the file, in the same parse that indexes it. Ting stores the
      level as written and gives it no meaning or order.
    - A declared file is a test file for every rule that asks (rules 48, 58, 59 and 60), whatever its path. A file
      with no declaration is judged by its path, as before. Ting requires the line of no file.
    - `ccting tests` answers every test file the index holds: its path, its level, and `declared` or `by-path`.
      A file found by its path has no level. `--level <word>` keeps the files of that level. It follows rule 53 as
      every answer does.
    - `affected` gives the declared level of each test it lists, and `--level <word>` keeps that level only.
    - `impact` marks each entry that lies in a test file.
    - The line is a `directive` under rule 66.

## Python reach beyond the fork's

69. **A Python call through a module global bound at run time binds to the functions defined in a file of their own name** (Bob, 2026-12-12, creator #26759: "in Dan's code a module global host is bound at run time; host.<name> resolves to the function <name> defined in bin/land_v55/**/<name>.py or share/<name>.py (one function per file, named after it)"). A call written `<name>.<function>(...)` whose `<name>` is a module-level name the file only declares (`host: object`, an annotation with no value) or never binds, and is not a Python builtin, binds to each module-level Python function named `<function>` defined in a file named `<function>.py` in the project.
   - Such a name is given its value from outside the file when it runs (a loader sets `module.host`), so no import and no type says where the call goes. A codebase that keeps one function per file, named after it, says it by the file's name.
   - Every such function is a target, so `affected` reaches each one the call may run (Dan defines `die` in two `die.py` files). A function of that name in a file of another name is not a target, and with no target the call stays `unresolved` (rule 46).
   - Each edge is bound as the by-name guess binds a lone method: `instance-method`, 0.7 (`docs/lanes/resolve.md`). So it is marked name-only and low-confidence where it appears (rules 49 and 50), and an answer holding it gives `name-only`.
   - Only one dot. A name the file imports, assigns or takes as a parameter, `self`, `cls`, and a longer chain (`host.json.loads(...)`) add nothing here and resolve as before.
70. **A Python file loaded by its path is imported** (Bob, 2026-12-12, creator #26759: "Python tests load source by path string (importlib spec_from_file_location with 'bin/land_v55/<name>.py'); resolve those to that file"). An `importlib.util.spec_from_file_location(...)` call whose location ends in string pieces naming a `.py` path is an import of the project file that path names, and the module loaded from that spec (the name `module_from_spec(spec)` is assigned to) binds as `import <file> as <name>` would, so `<name>.<function>(...)` resolves into that file.
   - The pieces are the string literals joined by `/` at the end of the location: `ROOT / "share" / "x.py"`, `ROOT / 'bin/land_v55/x.py'`, or one literal. They name the project file whose path ends with them, matched by whole path components. `Path(__file__).with_name("x.py")` names the calling file's sibling.
   - A location with no such pieces, or one that names no project file, adds nothing.
71. **An extensionless script whose first line is a Python shebang is indexed as Python** (the designer, while Bob was away, 2026-12-12, Orc-Ting #26700). A file with no extension in a folder's index scope whose first line starts `#!` and names `python`, `python3` or `python<major>.<minor>` as its interpreter (directly, or after `env` and its options) is read as a Python source file, as GitHub Linguist reads its interpreters. It is then a source file for rule 46, and one that fails to parse counts as `not-indexed`.
   - A file with no extension and no such line is passed over as before and is not counted (rule 46).
   - Discovery, a catch-up, a sync and the watcher read the first line of each extensionless file in scope to decide this, so an edit that adds or removes the shebang is seen as any other change is. A file that loses its shebang leaves the index as a removed file does; one that gains it is added.
   - **Against the fork (rules 69 to 71).** The fork's by-name guess for a member call takes methods only, it reads only `import` statements as imports, and its discovery reads files by extension, so it leaves rule 69's calls unresolved, rule 70's loads unlinked and rule 71's scripts out. All three are deliberate differences and rows in parity's known differences.

## One reader of test declarations

72. **One reader of test declarations, in a crate of its own that Jin links** (Bob, 2026-12-18, creator #27877: "Ting
    may make Jin's runs smaller but never stops a proof ... a small library crate in Ting's workspace that reads the
    codechi:test level line (Ting rule 68) and finds where a test name is declared; Ting uses it, Jin links it. One
    reader, lowest library, no duplicate").
    - The crate is `test-declarations` in Ting's workspace. It depends on no other crate, reads no file and keeps no
      state: each function answers from the text it is given. It is the only reader of rule 68's line in Ting:
      extraction gets each file's level through it, and every answer that gives a level is unchanged.
    - `CommentForms::of(<language>)` gives a language's comment forms (its line markers, and its block openers with
      their closers) by Ting's language name, as `ccting status` prints it, and none for a name it does not hold.
    - `declared_level(<text>, <forms>)` gives the level of rule 68's line in the text, or none. A byte-order mark and
      a first line starting `#!` are passed over, but `#![` is code. A block comment holds the line only when it
      opens and closes on that one line, with nothing after it.
    - `declarations(<text>, <Rust or Swift>, <names>)` lists each function or method the text declares under one of
      the names given, with Rust's `fn` or Swift's `func`, outside comments and string literals, in file order. Each
      comes with its name, the line its name is on (from 1) and its owner: the type whose block holds it, innermost
      (Rust `impl` and `trait`; Swift `class`, `struct`, `enum`, `actor` and `extension`, the last part of an
      extension's name), or none for a free function. A module is not an owner. An operator function (Swift
      `func ==`) has no name a runner gives a test, and is never listed (Coord-extract, 2026-12-18, #28549). It is
      how a caller finds where a test that a runner names without its file is declared.
    - The crate gives a level no meaning or order and decides nothing about tests. Which files to read, and what a
      level or a placed test means, stay with each caller.
    - A change to what the crate answers is a change to this rule. Jin links it at a Ting release and moves to a
      newer one when it chooses.

## Environment use, for Jin (accepted, not built)

75. **Ting marks each file that reads an environment variable** (Bob, 2026-12-19, through Director-Jin and creator
    #29030: "Ting makes a best-effort source scan for environment-variable use, flags each file that reads one, and
    exposes that flag to Jin"; #29071: option B, "approved for Ting's cleanup branch after the working release
    ships"). Accepted, not built: no lane builds it until an order names it, on the cleanup branch.
    - **The flag.** When it extracts a source file, Ting scans it, as best it can, for a read of an environment
      variable, and records whether it found one. `files -j` gives the flag on each file's entry.
    - **No new reach.** Jin runs every test whose file is flagged, and every test that reaches a flagged file through
      its dependencies. It finds the second kind with `affected` on the flagged files (rule 48), so Ting adds no reach
      of its own.
    - **The key is `readsEnv`,** on each entry of `files -j`, beside `isTest`. It is `true` when the scan found a read
      in the file, `false` when the file is in a language listed below and the scan found none, and `null` for a file
      in any other language, which the scan does not read. The text form of `files` does not show it.
    - **What counts as a read** is a use of one of the names below in the file's code, written as the list writes it
      or imported by that name. A name in a comment or a string does not count. A read made through an alias, a
      helper or a library is found only where a file writes one of these names; a test reaches that file through
      `affected`, as above.
      - Rust: `env::var`, `env::var_os`, `env::vars` and `env::vars_os` from `std::env`, and the macros `env!` and
        `option_env!`. A read whose variable is named by a string starting `CARGO_` does not count: cargo sets those
        variables from the package and its build, so they do not change a test's outcome while its code stays the
        same.
      - Python: `os.environ`, `os.environb`, `os.getenv` and `os.getenvb`. Any use of `os.environ` counts, a write
        included.
      - Go: `os.Getenv`, `os.LookupEnv`, `os.Environ`, `os.ExpandEnv`, `syscall.Getenv` and `syscall.Environ`.
      - JavaScript and TypeScript, JSX and TSX included: `process.env`, `import.meta.env`, `Deno.env` and `Bun.env`.
      - Swift: `environment` on `ProcessInfo.processInfo` or another `ProcessInfo`, and `getenv`.

      These are the languages of the test runners Jin drives (`cargo test`, `pytest`, `swift test` and `xcodebuild
      test`, `go test`, `vitest`). Another language joins the list by a plain edit when Jin runs tests in it.

## Tool faults

74. **Ting logs each of its tool faults** (Bob, house rule 3, creator #27986: "Every tool fault is logged
    automatically: one line with tool, version, reason, folder and minutes lost, in one shared log"; Orc-Ting,
    2026-12-18, #28565). Ting's tool faults are the ones listed below, each with its reason word. A new one is a
    change to this rule.
    - **The line.** The Ting process that meets the fault (the server, a builder process, the watchdog or a command)
      appends one JSON line:
      `{"time":"<UTC RFC 3339, seconds>","tool":"ccting","version":"<Ting's version>","reason":"<word>","folder":"<the root the call or job was for, absolute>","minutes_lost":M}`.
      M is a number with two decimals. For a fault of the server as a whole, `folder` is the state directory.
    - **The faults, and the minutes each lost:**
      - `job-deadline`: a builder job passed its deadline and was stopped (rule 10). M is the minutes it ran.
      - `status-deadline`: `status` left out what it did not read in time (rule 10). M is the time it took.
      - `not-ready`: a call got guidance in place of its result because its index or layer could not answer yet:
        rule 39's building note, its queued form included, or a layer whose catch-up did not finish within the
        call's bound (rule 11, No mixed revisions). M is the call's time from its receipt to its answer.
      - `unreachable`: a command or `serve --mcp` could neither reach nor start the server (rule 44). M is the
        time it spent trying.
      - `wedged`: the watchdog ended a server that had stopped answering (`CCTING_NO_WATCHDOG` turns it off). M is
        the time the server went unanswered.
      - `dead-process`: Ting found state left by a process that no longer runs, and cleared it: a `server.pid` or
        `builder.pid` naming no live process (rule 44), or the jobs of a builder process that ended while they
        ran, which are cut short (rules 9 and 56). There is one line for each file or job. M is a job's minutes
        run, and 0 for a file.
    - **The file.** `CCTING_FAULT_LOG`, set to an absolute path, names it. Otherwise it is `faults.jsonl` in the
      state directory, beside `savings.jsonl` (rule 28), so a test run that sets `CCTING_STATE_DIR` never writes
      the user's log. The folder is made if missing. Ting bounds its own file as rule 28 bounds `savings.jsonl`
      (16 MiB, one older file, `faults.jsonl.1`). A file the variable names is kept by that log's owner, and Ting
      never moves or cuts it.
    - **Logging never stops work.** Each line is appended in one write, so lines from several processes never
      interleave. A line that cannot be written is dropped, with no retry, message or delay, and the call or job
      goes on as the rule for its fault says.
    - **The shared log is Dan's.** Its path and line form are not yet defined. When they are, the variable points
      Ting at that file. If Dan's line form differs from this one, Ting writes Dan's, and that is a change to this
      rule. Reading the log, reporting a reason that comes back, and the daily table are the log owner's, not
      Ting's.

## How fast layers are ready

76. **How fast layers are ready** (Bob, 2026-12-20, creator #29885).
   - A folder's own layer of 5 to 30 changed files is ready within seconds of its open.
   - A cold build of a root the size of Moot's repository finishes in 30 to 120 seconds.
   - Both are measured on the machine Ting runs on, by validation. Orc-Ting sets the measures and thresholds. A
     test never measures speed.
