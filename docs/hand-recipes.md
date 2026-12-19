# Ting hand recipes

Steps the Orc runs by hand when Ting's own fault blocks its fix (house rule 2, METHOD-bootstrap-bypass,
Bob 2026-12-18). Each recipe ends with its way back. Record every use in one moot note under `codeteam/records`:
the commands, the evidence labelled "by hand", what was put back, and the commit to go back to.

Paths below are the defaults: state in `~/.local/state/ccting`, the binary at `~/.local/bin/ccting`, a folder's
index in `<folder>/.ccting`. The Mac and omega are both macOS on arm64, so one release build serves both.

## 1. Stop stuck Ting processes

1. Note the two pids first: `cat ~/.local/state/ccting/server.pid` (JSON, `"pid"`) and
   `cat ~/.local/state/ccting/builder.pid` (JSON, `"pid"`, with the `"serverPid"` that started it).
2. `ccting daemon --stop`
3. If `ps -p <builder pid>` still shows `ccting builder`, stop it: `kill <pid>`; if it is still there after 10 s,
   `kill -9 <pid>`. Do the same for the server pid.
4. Check: `pgrep -fl "^$HOME/.local/bin/ccting builder"` lists nothing, and the server pid is gone.

Leave the other `ccting serve --mcp` processes alone: each belongs to an agent session and reconnects to the next
server by itself.

Way back: none needed. The next `ccting` command or MCP session starts a server, and the server starts a builder.

## 2. Delete and rebuild one folder's index

An index is disposable (ADR 0124); deleting one loses nothing but the time to rebuild it.

1. Note what the folder is: `ccting status <folder>` (an overlay's last line reads `Layer build: ...`), and for an
   overlay its base from `ccting project list`.
2. Delete the index: `ccting uninit --force <folder>`. This also drops the folder's registration.
3. Rebuild:
   - an overlay: `ccting project register <folder> --base <base>`; only its layer builds;
   - a main checkout or a folder with no base: `ccting init -y <folder>`.
4. Wait on `ccting checkpoint --json <folder>`: exit 75 while it builds or waits, exit 0 with `"fresh":true` when done.

Way back: repeat step 3 with the old registration from step 1.

Do not run `ccting sync` or `ccting changed` by hand on an overlay on 1.1.2: they can wait with no builder job
(spec rule 40, fixed in 1.1.3). Use step 2 instead.

## 3. Run Ting's tests without Jin

Only when Jin is the blocked tool. Run in an orc folder; the output is the hand evidence.

1. `export CCTING_STATE_DIR=<scratch folder>` so no test touches the machine's server.
2. `make check`
3. For each target: `make test-one DIR=crates/tessera/tests/<lane> GROUP=integration`, for sync, server, cli and
   tools, and `make test-one DIR=crates/store/tests GROUP=integration`.
4. `ccting daemon --stop` with the same `CCTING_STATE_DIR`.
5. Keep the full logs; quote the `test result:` line of each target.

Way back: nothing to undo; delete the scratch folder.

## 4. Build ccting from one commit

1. In an orc request folder at the commit: `git rev-parse HEAD` and note it.
2. `make bin-release`. The binary is `cargo-target/release/ccting`.
3. Check it: `cargo-target/release/ccting --version` prints the version and the commit from step 1.

Way back: nothing installed yet.

## 5. Install it on the Mac and omega

On the Mac:

1. Record the build it replaces: `ccting --version`.
2. Keep it: `cp ~/.local/bin/ccting ~/.local/bin/ccting-<old version>.bak`.
3. Stop Ting (recipe 1).
4. `cp <folder>/cargo-target/release/ccting ~/.local/bin/ccting`
5. Check: `ccting --version` prints the new version and commit; `ccting status <a built folder>` answers.

On omega (`ssh omega`, macOS arm64):

6. `ssh omega "~/.local/bin/ccting --version"` and record it.
7. `ssh omega "cp ~/.local/bin/ccting ~/.local/bin/ccting-<old version>.bak"`
8. `scp <folder>/cargo-target/release/ccting omega:.local/bin/ccting.new`
9. Stop Ting on omega: recipe 1 there, each command run as `ssh omega "<command>"`.
10. `ssh omega "mv ~/.local/bin/ccting.new ~/.local/bin/ccting && ~/.local/bin/ccting --version"`

Then tell the other Orcs the shared install changed, with the old and new versions.

Way back: stop Ting (recipe 1), then `cp ~/.local/bin/ccting-<old version>.bak ~/.local/bin/ccting` on each
machine, and check `ccting --version`.
