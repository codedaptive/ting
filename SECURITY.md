# Security Policy

Ting runs on your machine, as you, and reads the code you point it at. It is at version 1.0.0. This document says
what it touches, what it does not defend against, and how to report a problem.

## What Ting does on your machine

### Reads

- **The files of a project you index,** under the project root, leaving out what the project's ignore rules leave
  out.
- **Git, read-only.** For a project in a git repository it asks git where the working copy is, which files are
  tracked or ignored, what HEAD is, which worktrees exist, and the content of a file at a revision. It never
  commits, stages, checks out or moves a ref.

### Refuses

- **System and credential folders.** `ccting init` and `ccting index` refuse your home folder, a parent of it,
  or the filesystem root, unless you pass `--force`. A tool call is refused when its `projectPath` is one of the
  system roots themselves (`/`, `/etc`, `/usr`, `/var`, `/tmp` and the like), or is `~/.ssh`, `~/.gnupg`, `~/.aws`
  or `~/.config` or anything under them.
- **Paths outside the session's repository.** An MCP session answers only for the repository it was launched in
  and that repository's git worktrees or, launched outside git, the launch directory and what is below it. A path
  outside them gets guidance, not results.

### Writes

- **`<project>/.ccting/`:** the index (`ccting.db` and its search files) and a `.gitignore` that keeps the
  folder out of git.
- **The server's state folder,** `~/.local/state/ccting` (`$XDG_STATE_HOME/ccting` when set) or the absolute
  path in `CCTING_STATE_DIR`: among other files,
  the server's lock, its Unix socket, its log, the builder's log and the build queue. When that folder's path is
  too long for a Unix socket, the socket goes in the system temp folder as `ccting-server-<hash>.sock`.
- **`ccting install`, only when you run it:** `~/.local/bin/ccting` (not for a binary under `/opt/homebrew`, `/usr/local` or `/home/linuxbrew/.linuxbrew`), a skill file
  and an MCP entry for each agent harness you pick (`~/.claude.json` or the project's `.mcp.json`,
  `~/.codex/config.toml`, `~/.cursor/mcp.json`, and a `skills/ccting/SKILL.md` under `~/.claude`, `~/.agents` or
  `~/.cursor`), and on macOS or Linux a login service (`~/Library/LaunchAgents/com.codedaptive.ccting.plist`, or
  `~/.config/systemd/user/ccting.service`). It records each in `install.json` in the state folder, and
  `ccting uninstall` removes exactly those.
- **Git hooks, only when you agree.** Where live file watching is off (`CCTING_NO_WATCH=1`, or WSL with the
  project on a `/mnt/` Windows drive), `ccting init` offers to add a block that runs `ccting sync` to the
  repository's `post-commit`, `post-merge` and `post-checkout` hooks. It is written when you accept the offer or
  pass `--yes`. Existing hook content is kept, and a hook that is not a shell script is left alone. This is the
  only write into a repository's git folder.
- **`<project>/ccting.json`, only when you agree.** After a first build that found no symbols, `ccting init` offers
  to index the nested git repositories the project's `.gitignore` excludes, and writes their patterns into this
  file when you accept. `--yes` declines.

### Runs

- **`git`,** for the reads above.
- **Itself,** as the background server and as the index builder.
- **`ccting install` and `uninstall` only:** `launchctl` and `id` on macOS, `systemctl --user` on Linux, to
  register and remove the login service.
- **On macOS, `ps`, `/usr/bin/vm_stat` and `/bin/cp`,** to tell a lock's holder from a later process with the same
  pid, to size the indexing work, and to copy an index between worktrees.

### The network

- **The server listens on this machine only.** It listens on a Unix socket in its state folder, which it makes
  readable and writable by its owner only, and serves MCP over HTTP on `127.0.0.1`, never on another interface, at
  the port recorded in `<state>/http-port`. It refuses (403) a request whose `Host` or `Origin` names another host, so a
  web page cannot call it; beyond that it has no authentication, and any process on this machine, under any account, can call the tools. `ccting botlink --http` accepts only a URL on this machine's loopback
  (`127.0.0.1` or `localhost`) and refuses any other address.
- **Ting makes no network call.** It has no HTTP client and no telemetry, and the git commands it runs read the
  local repository; none of them names a remote. Only the installers download, from GitHub.
- **Compiled in, not configured.** Ting stores its index through PersistenceKit's SQLite backend.
  PersistenceKit also contains a PostgreSQL backend with TLS support, and that code is part of the binary.
  Ting configures no PostgreSQL connection.

## What this does not defend against

**Your machine is the boundary.** The index and the server's socket belong to your user account. Any process
running as you can read the index files and talk to the server. Ting has no accounts, no tokens and no access
control beyond the repository a session was launched in.

**The index is as sensitive as the source.** It holds symbol names, signatures, doc comments, file paths and
search text derived from the code. Protect `.ccting/` as you protect the code it was built from, and do not
commit it.

**Source reaches the agent as written.** The tools return file content verbatim. Ting does not sanitise it. An
agent that indexes a repository it does not trust should treat the returned source as untrusted text, as it would
if it had read the file itself.

**Answers are not proof.** Call edges across files may be bound by name, and one can be wrong. Do not use a
Ting answer as the only evidence that code is unreachable or that a change is safe.

**Hooks run with your privileges.** A git hook Ting installs runs `ccting sync` as you after a commit, merge
or checkout. It runs whichever `ccting` comes first on `PATH`.

**Ting keeps to its own names and folders.** Ting 1.0.0 carries no CodeGraph name on its own things: its index is
`<project>/.ccting/ccting.db`, its server's state is in `~/.local/state/ccting` or `CCTING_STATE_DIR`, and its MCP
server registers as `ccting`. It never reads, writes or removes a project's `.codegraph/` folder,
and its own code reads no `CODEGRAPH_*` variable, so CodeGraph can run beside it. The one exception is the
parsing kernel under `kernel/`, which Ting uses as CodeGraph wrote it: it reads `CODEGRAPH_VALUE_REFS` (`0` turns
off value-reference edges) and `CODEGRAPH_KERNEL_CCPP_ERROR_EXTRACT` (a measurement switch for parity runs), the
same two variables, with the same meaning, as CodeGraph's own kernel.

## Verifying your binary

Every release on the [releases page](https://github.com/codedaptive/ting/releases) has a `checksums.txt` signed with
minisign (`checksums.txt.minisig`). The curl installer checks both before it installs. To check by hand, verify the
signature with minisign, using the key in `distribution/minisign.pub`, then compare the archive's SHA-256 with its
line in `checksums.txt`:

```sh
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
shasum -a 256 -c checksums.txt --ignore-missing
```

Building from source is the other way to know what you run.

## Advisories that remain in Cargo.lock

- **RUSTSEC-2026-0459 (libsqlite3-sys 0.28.0):** the fix is in 0.39.0, but PersistenceKit and EstateEncryption
  (moot-system v1.1.9, the newest tag) require rusqlite 0.31, and Cargo allows only one libsqlite3-sys in a build,
  so it moves when moot-system moves.
- **RUSTSEC-2026-0543 (chrono 0.4.45):** chrono is marked unmaintained with no fixed release, and PersistenceKit and
  postgres-types depend on it.
- **RUSTSEC-2025-0013 (resolve):** this advisory is for the crates.io crate `resolve`, which Ting does not use; the
  match is Ting's own workspace crate `crates/resolve`, which has the same name.

## Reporting a vulnerability

**Do not open a public issue for a security problem.**

Use GitHub's "Report a vulnerability" form under this repository's Security tab, or email
<security@codedaptive.com>.

A useful report names the command or MCP tool involved, the version (`ccting --version`) or commit, the platform,
and enough detail to reproduce what you saw.

## What counts

- Ting reading or returning files outside the project or the session's repository.
- A write outside `.ccting/`, the state folder, the git hooks, `ccting.json` and the install files described
  above.
- A way for another user or a remote party to reach the server.
- A crafted source file, repository layout or ignore file that makes Ting run a command, crash the server or
  corrupt an index.

## What to expect

Ting is maintained on a best-effort basis. We read security reports, work confirmed problems
privately, and disclose once a fix has shipped. There is no bug bounty and no response-time guarantee.

## Supported versions

| Version | Status |
|---|---|
| `main` (1.0.0) | The only line. Fixes land here |
