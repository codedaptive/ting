//! No CLI command opens the index in its own process: the machine server answers (server spec rules 39 and 40).
//!
//! Each command runs under macOS `sandbox-exec` with a profile that denies reading the data of, and writing, any
//! file under the fixture's index folder; its metadata stays readable. The machine server is started
//! outside the sandbox first, so it reads the index as usual. A command that opens the index in the CLI process
//! (the database or a probe of its schema) fails to read it; a command the server answers prints index data, and
//! `changed` prints the paths the server accepted for re-read. The commands to cover are not listed by hand: every
//! name the `ToolRegistry` holds as a CLI command (`prompt-hook` among them) and every tool's command name must have
//! a row in `ROWS`, except `status`, which is checked on its own below. `prompt-hook`'s row is given a payload on
//! stdin. The `status` answers, sandboxed and plain, are
//! checked first, before `changed` moves the index: to be byte-equal, to carry the fixture's project path (and, in
//! JSON, its `indexPath`), and against fixed text and JSON pins with only paths, sizes, times, versions and write
//! counts masked, the text's WAL size line dropped and the index revision set to the fixture's HEAD; the text kind
//! rows, which the pin collapses, are compared with `KIND_ROWS`. Sandboxed `sync`, `init`, `index` and `uninit`
//! check that the server's builder can write and remove indexes without the CLI accessing the index folder. Init and
//! index also check the builder's progress output, including verbose and quiet modes.

mod expected;
mod maintenance;
mod sandbox;
use expected::*;
use sandbox::*;

use crate::masked_status_json::masked_status_json;
use crate::masked_status_text::masked_status_text;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::cli_server::{started, Server};
use graph_data::DEFAULT_INDEX_DIR;
use ::store::location::{DATABASE_FILENAME};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

/// Every command answers from a CLI process that cannot read the index, so none opens it itself.
#[test]
fn zit_no_cli_command_opens_the_index_the_server_answers() {
    let registry = ::cli::registry::tool_registry();
    let mut names: Vec<String> = registry.cli_command_names().into_iter().map(str::to_owned).collect();
    assert!(names.iter().any(|name| name == "prompt-hook"), "prompt-hook is not registered");
    names.extend(registry.definitions().into_iter().map(|definition| {
        let name = definition["name"].as_str().unwrap();
        TOOL_ALIASES.iter().find(|(tool, _)| *tool == name).map_or_else(
            || name.replace('_', "-"),
            |(_, command)| (*command).to_owned(),
        )
    }));
    let missing: Vec<_> = names.iter().filter(|name| {
        name.as_str() != SEPARATELY_CHECKED_COMMAND && !ROWS.iter().any(|(args, _)| args[0] == name.as_str())
    }).collect();
    assert!(missing.is_empty(), "commands missing sandbox rows: {missing:?}");

    let _slot = process_slot(false);
    let fixture = Repo::new("no-cli-index-open");
    let fresh_fixture = Repo::new("no-cli-index-open-fresh");
    let root2 = fresh_fixture.repo();
    let profile2 = profile(&root2);
    let root = fixture.repo();
    std::fs::create_dir_all(root.join("src")).unwrap();
    commit(&root, FIRST, "first");
    commit(&root, &format!("{FIRST}{SECOND}"), "second");
    let head = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let server = Server::new(fixture.dir.join("state"));

    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    // Started outside the sandbox, the server reads the index; the sandboxed commands below only reach it.
    let warm = started(&server, &root, &root, &["explore", "alpha"]);
    assert_eq!(warm.status.code(), Some(0), "explore: {}", String::from_utf8_lossy(&warm.stderr));

    // The profile must deny the index's data, or a passing row would prove nothing.
    let profile = profile(&root);
    let mut cat = Command::new(SANDBOX_EXEC);
    let cat = cat.args(["-p", &profile, "/bin/cat"]).arg(root.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME)).output().unwrap();
    assert!(!cat.status.success(), "the sandbox let the index be read");
    assert!(String::from_utf8_lossy(&cat.stderr).contains("Operation not permitted"), "{cat:?}");

    // Status first: the rows end with `changed`, which has the server re-read the file and moves the index.
    let expected_text = STATUS_TEXT.replace("<head>", &head);
    let mut expected_json: serde_json::Value = serde_json::from_str(STATUS_JSON).unwrap();
    expected_json["indexState"][0]["revision"] = head.clone().into();
    let canonical = std::fs::canonicalize(&root).unwrap();

    // Fix glyphs and colours; mask fields that vary between runs or with the build, and collapse kind rows for the pin.
    let env = [("CCTING_ASCII", "1"), ("NO_COLOR", "1")];
    for args in [&["status"][..], &["status", "-j"][..]] {
        let plain = server.command(&root).args(args).envs(env).output().unwrap();
        let confined = sandboxed(&server, &root, &profile, args, &env, None);
        assert_eq!(plain.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&plain.stderr));
        assert_eq!(confined.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&confined.stderr));
        assert_eq!(confined.stdout, plain.stdout, "{args:?}");
        for output in [&confined.stdout, &plain.stdout] {
            let text = std::str::from_utf8(output).unwrap();
            if args.len() == 1 {
                assert_text_status(text, &root, &canonical, &expected_text);
            } else {
                assert_json_status(text, &root, &canonical, &expected_json);
            }
        }
    }

    let mut failures = Vec::new();
    let hook_input = serde_json::json!({"prompt": "how does alpha work?", "cwd": root}).to_string();
    for (args, token) in ROWS {
        let stdin = (args[0] == "prompt-hook").then_some(hook_input.as_str());
        let output = sandboxed(&server, &root, &profile, args, &[], stdin);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let token = if args[0] == "checkpoint" { format!("{token}{head}") } else { token.to_string() };
        // checkpoint exits 3 when the index is behind the tree; 1 is a failure.
        let code_ok = match args[0] {
            "checkpoint" => matches!(output.status.code(), Some(0 | 3)),
            _ => output.status.code() == Some(0),
        };
        let answered = stdout.contains(&token) && (args[0] != "changed" || accepts_a_rs(&stdout));
        if !code_ok || !answered {
            failures.push(format!(
                "{}: exit {:?}, answered with {token:?}: {}; stderr: {}",
                args.join(" "),
                output.status.code(),
                answered,
                String::from_utf8_lossy(&output.stderr).trim_end()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} commands did not answer without reading the index:\n{}",
        failures.len(),
        ROWS.len(),
        failures.join("\n")
    );

    maintenance::check(&server, &fixture, &root, &profile, &root2, &profile2);
}
