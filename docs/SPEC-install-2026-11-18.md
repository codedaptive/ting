# Install: spec for Ting (2026-11-18, Designer-Tessera)

Each tool installs itself the same way, modelled on `mootx01 install`. The same contract holds in Ting
(`ccting`), Mortar (`mr`) and Temperare (`tm`), and each repo writes its own code in its cli lane. The model is
`mootx01 install` (mootx01-ce `apps/mootx01/Sources/mootx01/Commands/InstallCommand.swift`). Where a line below
does not settle a detail, the model does. `docs/adr/` records when this spec changed and why.

## Where things go

1. **`ccting install` places the binary at `~/.local/bin/ccting`, with no root.** If `~/.local/bin` is not on
   PATH, install says so, as the model does (InstallCommand.swift:602-606).
2. **Config goes in `~/.config/ccting`, state and caches in `~/.local/state/ccting`** (XDG: `$XDG_CONFIG_HOME`
   and `$XDG_STATE_HOME` when they are set). The server's state directory (lock, sockets, maintenance record)
   defaults there instead of the fork's `~/.codegraph`; `CCTING_STATE_DIR` still overrides it (server spec rule 0).
   - **`~` is the user's home, found as the fork finds it (`os.homedir()`).** On macOS and Linux it is `HOME` when
     that is set and not empty, otherwise the account's home. On Windows it is `USERPROFILE` when that is set and
     not empty, otherwise the account's profile folder; `HOME` is not read there. So a scheduled task or a service
     with no `HOME` still finds it. With no home at all, the command fails, naming the folder it could not place.
     Every part of Ting (install, the server, the CLI, the store) reads the home this one way.
3. **A package manager's binary is used where it is.** When the running binary is under a package manager prefix
   (`/opt/homebrew`, `/usr/local`, and Homebrew's default Linux prefix `/home/linuxbrew/.linuxbrew`), install skips
   placement, as `mootx01 install --no-place` does. The check compares resolved paths (the binary and each prefix with
   symlinks followed, the raw path when one does not resolve), whole path components only, so a symlinked prefix
   still matches and `/usr/localx` does not. `--no-place` forces the skip.

## The name

4. **`ccting` is the binary's one name** (MISSION, "Names"). Install places no link and no second name.
5. Removed on 2026-11-29 (ADR 0036): with one name there is no link, so there is no clash to look for.

## Harness wiring: offered, never required

6. **The bare binary works alone.** Nothing below is needed to run `ccting`.
7. **`--target`** is a comma list of detected harnesses (`claude`, `codex`, `grok`). The default is an
   interactive picker that asks for each harness and changes nothing without a yes. **`-y`** installs everything
   detected, with no prompts: every detected harness, and `--mode both` unless `--mode` is given.
   - **`grok` is Grok Build,** the CLI and the desktop app (Bob, 2026-12-11, creator #25840). It is detected by a
     `~/.grok` folder or a `grok` on PATH. Install wires `~/.grok` once for both. The desktop app reads
     `~/.grok/skills` (seen on Bob's Mac, 2026-12-11); that it reads the MCP servers in `~/.grok/config.toml` is not
     yet shown, so the README names the desktop app only once the install test shows it lists `ccting`'s tools.
   - **Cursor is not offered** (Bob, 2026-12-11). Install never writes `~/.cursor`.
8. **`--mode skill`** writes Ting's skill file. For Claude Code that is `~/.claude/skills/ccting/SKILL.md`;
   with `--location local`, the project's `.claude/skills/ccting/SKILL.md`. For Grok Build it is
   `~/.grok/skills/ccting/SKILL.md`. The skill text ships inside the
   binary, so it matches the installed version.
9. **`--mode mcp`** wires Ting's MCP server, as the model wires its own; **`--mode both`** does both. The entry
   is named `ccting`, so the tools are `mcp__ccting__*` (`explore`, `callers`, ...) and the worktree hook matches
   `mcp__ccting__.*` (`SPEC-ting-server.md` rule 0 and item 7).
   Install writes `<binary> serve --mcp` for every harness so the first session can start Ting on demand.
   It registers no login service and leaves the server and its port alone (ADR 0114).
     - Grok Build gets `serve --mcp`: its MCP config takes only fixed header values, so it cannot fill the launch
       folder. Install adds it with `grok mcp add ccting -- <binary> serve --mcp` (user scope), not by editing
       `~/.grok/config.toml` by hand, and uninstall removes it with `grok mcp remove ccting`. Where `grok` is not on
       PATH, install skips the MCP step for Grok Build and says so.
       - `grok mcp add` adds or replaces, so install first runs `grok mcp list`. A `ccting` entry there that install's
         record does not name is someone else's: item 10 applies.
       - A `grok mcp add` that fails is reported with grok's own error output, nothing is recorded for it, and the
         other steps go on, as a failed file write does.
       - The record for this entry is its name, `ccting`, and its scope, `user`, since it has no path of its own.
10. **Install never replaces what it did not place.** If a harness already has a `ccting` MCP entry, or a
    `ccting` skill file, that install did not write, install leaves it, skips that
    step and says so. The model does the same with a foreign entry (InstallCommand.swift:252-253).
11. **Install writes no hooks.** codeteam deploys the worktree hook (`SPEC-ting-server.md` item 14).

## Uninstall

12. **`ccting uninstall` removes exactly what install placed,** and nothing else: the binary, skill
    files, MCP entries and any login service recorded by an earlier install. Install records each thing it placed in its state directory, and uninstall removes what
    that record names. It never touches a project's index, the state the server keeps, or anything of the fork's.
    - A record written before Cursor was dropped still reads: `cursor` is a retired harness, and uninstall removes
      the Cursor items it names. Install writes no new ones (item 7).

## Version

13. **`ccting --version` prints the version and the commit** it was built from.

## Against the fork

14. The fork's installer stays left out (MISSION, "Left out"); this replaces it. The state directory default
    (item 2) and the `--version` line (item 13) differ from the fork, and each is a row in parity's known
    differences.

## Tests

15. Install and uninstall into a temporary HOME; harness detection on fake config dirs; skipped placement under a fake package-manager prefix.
16. Bob asked for a report when this has landed and `ccting install -y` works on his Mac.

## Done

17. Install is outside Done (MISSION, "Beyond the fork"). It lands when it is ready; Done does not wait on it.

## The install script

18. **`install.sh` checks the release's minisign signature before it places anything, and never skips the check**
    (Bob, 2026-12-11, creator #25846). When `minisign` is not installed, it fetches a pinned copy (jedisct1/minisign
    0.12 for the platform, its SHA-256 fixed in the script) into its temporary folder and uses that, as Wuji's
    `install.sh` does. If the fetch or the hash check fails, it stops and names how to install minisign.
