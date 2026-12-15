# Contributing to Ting

Open an issue before starting a pull request. For an incorrect answer, include the command or
Model Context Protocol (MCP) tool and its arguments, the expected and actual results, the platform,
and the output of `ccting --version`. A small example in the original language helps reviewers
reproduce the problem. Report security issues privately using [the security policy](SECURITY.md).

## Build from source

Use stable Rust with Cargo and rustfmt, a C compiler for the bundled language parsers, and Git.
Cargo fetches dependencies from the registry and Git repositories. The
[workspace manifest](Cargo.toml) also uses local paths for the server library, `ccsrvlib`.
Place its checkout beside Ting so Cargo can find `../ccsrvlib/crates/` from the Ting root.

Run these commands from the directory containing Ting's [Cargo.lock](Cargo.lock).

```sh
cargo build --release --locked -p ccting --bin ccting
target/release/ccting --version
target/release/ccting --help
```

On Windows the executable is `target\release\ccting.exe`. The package is named `ccting` in
[crates/tessera/Cargo.toml](crates/tessera/Cargo.toml). Its [entry point](crates/tessera/src/main.rs)
connects the command dispatcher to the server and installer. Use the [source map](docs/README.md)
to follow a request from the terminal or an agent to the code that answers it.

## Choose where to make a change

- For a command, start with its argument parser and the tool or server operation it calls.
  For example, [the installer](crates/cli-host-install/src/install_command.rs) calls
  [the option parser](crates/cli-host-harness/src/parse_install_args.rs). The
  [parser cases](crates/cli-host-harness/tests/cases/parse_install_args_tests.rs) exercise accepted
  options and errors.
- For an MCP tool, check the [registry](crates/cli-registry/src/tool_registry.rs), the input schema
  and the handler. When a CLI command and an MCP tool answer the same question, keep the underlying
  logic in one place and check both entry points.
- For a missing call or an incorrect definition, follow the file through parsing, reference resolution
  and graph lookup. Send upstream parser fixes to
  [Codedaptive's CodeGraph fork](https://github.com/codedaptive/codegraph). Follow the
  [kernel update procedure](docs/KERNEL.md) to bring them into Ting.
- Send grammar changes to the grammar's own repository. The [grammar source list](kernel-grammars/grammars/SOURCES)
  and [kernel build script](kernel/build.rs) record their origins.

## Organize the code

Follow the [small-files charter](docs/CHARTER-small-code-files-2026-10-30.md).
Give each source file one purpose and name it after its public symbol. Keep private helpers with
their caller. Use module roots to declare files and re-export the public interface.

Put shared behavior in the lowest library that serves all its callers. Keep logic dependent on
interfaces and connect concrete implementations at the program entry point. In an indexed checkout,
`ccting refactor-candidates` can help you spot [dependency and duplication problems](README.md#find-refactoring-candidates).

## Check the change

Format the code, check the workspace and exercise the packages you changed. For the installer
example above, run

```sh
cargo fmt
cargo check --workspace --all-targets
cargo test --locked -p cli-host-harness --test contract
```

The [Makefile](Makefile) also provides focused commands. The test targets use
[scripts/test_one.sh](scripts/test_one.sh). The file-size check uses Python.

| Task | Example |
|---|---|
| Check one crate and its targets | `make check DIR=crates/cli-host-harness` |
| Run the integration group for one crate | `make test-one DIR=crates/cli-host-harness GROUP=integration` |
| Run the release validation target | `make test-one DIR=crates/tessera-cli-server-validation GROUP=validation` |
| Review source file sizes | `make lines DIR=crates/cli-host-harness` |
| Build the debug or release executable | `make bin` or `make bin-release` |

Use unit tests for isolated logic, integration tests for interactions between components and
release validation for end-to-end behavior. Examples include [explore routing](crates/tessera-explore/tests/routing.rs),
[refactoring across packages](crates/tessera/tests/refactor.rs) and
[server behavior](crates/tessera-cli-server-validation/tests/server/).

## Submit a pull request

Keep the change focused. Describe the behavior it changes, why it matters and how you checked it.
Call out changes to command output, tool responses, exit codes or help text. Include a regression
case for a bug fix. Contributions use the project's [MIT license](LICENSE).
