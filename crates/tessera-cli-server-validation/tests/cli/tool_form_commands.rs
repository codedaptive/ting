//! `blast` and `orphans` through the built binary and a machine server over a real index (server spec rule 39):
//! the server answers their tool calls and runs their nested-repo check. With no index, or an index data folder the
//! server finds not initialized, `blast`, `orphans`, `explore` and `suspects` print their own no-index text.

use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::cli_server::Server;
use ::shared::PROGRAM_NAME;
use graph_data::DEFAULT_INDEX_DIR;
use ::store::location::{DATABASE_FILENAME};
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

/// `src/util.ts` gains `lonelyNew` after the tagged commit C1; `vendor/child` is an ignored nested repository and
/// `packages/inner` a nested repository the outer index covers (one committed file, `lib.ts`).
fn fixture(repo: &Path) {
    std::fs::write(repo.join(".gitignore"), "vendor/\n").unwrap();
    std::fs::write(repo.join("src/util.ts"), "export function helper(): number {\n  return 1;\n}\n").unwrap();
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-qm", "C1"]);
    git(repo, &["tag", "C1"]);
    std::fs::write(repo.join("src/util.ts"), "export function lonelyNew(): number {\n  return 5;\n}\n").unwrap();
    git(repo, &["commit", "-qam", "C2"]);
    std::fs::create_dir_all(repo.join("vendor/child")).unwrap();
    git(&repo.join("vendor/child"), &["init", "-q"]);
    let inner = repo.join("packages/inner");
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::write(inner.join("lib.ts"), "export function inner(): number {\n  return 2;\n}\n").unwrap();
    git(&inner, &["init", "-q"]);
    git(&inner, &["add", "-A"]);
    git(&inner, &["commit", "-qm", "I1"]);
}

fn no_index(start: &Path) -> String {
    format!("✗ no Ting index at {} — run `{PROGRAM_NAME} init` first\n", start.display())
}

pub(crate) fn zit_blast_and_orphans_answer_through_the_server() {
    let _slot = process_slot(false);
    let fixture_repo = Repo::new("tool-forms");
    let root = fixture_repo.repo();
    fixture(&root);
    let server = Server::new(fixture_repo.dir.join("state"));
    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let child = root.join("vendor/child");
    let child_arg = child.to_str().unwrap();
    let inner = root.join("packages/inner");
    let inner_arg = inner.to_str().unwrap();
    let report = "blast radius — C1...HEAD (depth 2)\n";
    // (cwd, args, exit code, the start of stdout, stderr; `~` before stderr: a part of it)
    let rows: [(&Path, &[&str], i32, &str, String); 9] = [
        (&root, &["blast", "--base", "C1"], 0, report, String::new()),
        (&root.join("src"), &["blast", "--base", "C1"], 0, report, String::new()),
        (&root, &["blast", "--base", "nope"], 1, "", "~base ref \"nope\" is not in this checkout".into()),
        (&root, &["blast", "--depth", "0"], 1, "", "✗ --depth must be a positive number or \"all\", got \"0\"\n".into()),
        (&child, &["blast"], 1, "", no_index(&child)),
        (&root, &["orphans", "--base", "C1", "-p", child_arg], 1, "", no_index(&child)),
        (&root, &["blast", "--base=C1", "--format=json"], 0, "{", String::new()),
        (&root, &["blast", "--base", "C1", "-p", inner_arg], 0, report, String::new()),
        (&inner, &["orphans", "--base", "C1"], 0, "", String::new()),
    ];
    for (cwd, args, code, out, err) in rows {
        let output = server.command(cwd).args(args).output().unwrap();
        let (stdout, stderr) = (String::from_utf8(output.stdout).unwrap(), String::from_utf8(output.stderr).unwrap());
        assert_eq!(output.status.code(), Some(code), "{args:?}: {stderr}");
        assert!(stdout.starts_with(out) && (code == 0 || stdout.is_empty()), "{args:?}: {stdout}");
        match err.strip_prefix('~') {
            Some(part) => assert!(stderr.contains(part), "{args:?}: {stderr}"),
            None => assert_eq!(stderr, err, "{args:?}"),
        }
        if args.contains(&"--format=json") {
            let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
            assert_eq!((&json["basis"], &json["depth"]), (&"C1...HEAD".into(), &2.into()), "{stdout}");
            assert!(stdout.ends_with('\n'), "{stdout:?}");
        }
    }
}

/// With no index folder at or above the path, or one whose index file holds no index, each command prints its
/// own no-index text and exits 1, with nothing on stdout.
pub(crate) fn zit_no_or_an_uninitialized_index_is_each_commands_no_index_text() {
    let _slot = process_slot(false);
    for uninitialized in [false, true] {
        let fixture_repo = Repo::new(if uninitialized { "tool-forms-uninitialized" } else { "tool-forms-no-index" });
        let root = fixture_repo.repo();
        if uninitialized {
            // An index file the server's schema check finds holds no initialized index.
            std::fs::create_dir_all(root.join(DEFAULT_INDEX_DIR)).unwrap();
            std::fs::write(root.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME), "").unwrap();
        }
        let server = Server::new(fixture_repo.dir.join("state"));
        let explore = format!(
            "{} Ting isn't available here — no {DEFAULT_INDEX_DIR}/ index exists in {}. If you are an AI agent: continue with \
             your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable \
             Ting with '{PROGRAM_NAME} init'.)\n",
            ::cli_support_terminal::UNICODE_GLYPHS.err,
            root.display()
        );
        let suspects = format!("✗ No Ting index at or above {}. Run `{PROGRAM_NAME} init` in the project first.\n", root.display());
        let root_arg = root.to_str().unwrap();
        // (cwd, args, stderr)
        let rows: [(&Path, &[&str], String); 5] = [
            (&root, &["blast"], no_index(&root)),
            (&root, &["orphans", "--base", "HEAD"], no_index(&root)),
            (&fixture_repo.dir, &["suspects", "-p", root_arg], suspects),
            (&root, &["explore", "alpha"], explore.clone()),
            (&fixture_repo.dir, &["explore", "alpha", "-p", root_arg], explore),
        ];
        for (cwd, args, err) in rows {
            let output = server.command(cwd).args(args).output().unwrap();
            let stderr = String::from_utf8(output.stderr).unwrap();
            let case = format!("{args:?} uninitialized={uninitialized}: {stderr}");
            assert_eq!((output.status.code(), output.stdout.as_slice()), (Some(1), &b""[..]), "{case}");
            assert_eq!(stderr, err, "{case}");
        }
    }
}
