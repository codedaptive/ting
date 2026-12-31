// codechi:test zit
use crate::cli_server::Server;
use crate::process_slot::process_slot;
use ::shared::test_repo::git;
use ::shared::test_support::TempDir;
use std::path::Path;

fn lineage(root: &Path) {
    std::fs::write(root.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    for n in 1..9 {
        let branch = format!("b{n}");
        let parent = if n == 1 { "main".to_owned() } else { format!("b{}", n - 1) };
        git(root, &["checkout", "-q", "-b", &branch]);
        git(root, &["config", &format!("branch.{branch}.ccvcslibparent"), &parent]);
        std::fs::write(root.join(format!("{branch}.rs")), format!("pub fn {branch}() {{}}\n")).unwrap();
        git(root, &["add", "."]);
        git(root, &["commit", "-q", "-m", &branch]);
    }
}

#[test]
fn zit_late_status_over_the_lineage_ceiling_gives_the_guidance_at_exit_0() {
    let _slot = process_slot(false);
    let temp = TempDir::new("late-status-lineage-ceiling");
    let root = &std::fs::canonicalize(&temp.path).unwrap();
    lineage(root);
    let server = Server::outside_root();
    let tokens = [root.display().to_string(), "has 9 lineage levels".into(), "at most 8".into(),
        "branch.<branch>.ccvcslibParent".into(), "shared::LINEAGE_LEVEL_CEILING".into()];
    let mut failures = Vec::new();
    for (args, json) in [
        (&["status"][..], false),
        (&["status", "--json"][..], true),
    ] {
        let output = server.command(root).args(args)
            .env_remove("CCTING_DIR")
            .env("CCTING_STATUS_DEADLINE_MS", "60000")
            .env("CCTING_NO_WATCH", "1")
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let guidance = |text: &str| tokens.iter().all(|token| text.contains(token));
        let correct = if json {
            serde_json::from_str::<serde_json::Value>(&stdout).ok().is_some_and(|value| {
                value.as_object().is_some_and(|object| object.len() == 1
                    && object.get("message").and_then(|message| message.as_str()).is_some_and(guidance))
            })
        } else {
            guidance(&stdout)
        };
        if output.status.code() != Some(0) || !correct {
            failures.push(format!("deadline 60000, {args:?}: exit {:?}, stdout: {stdout}, stderr: {}",
                output.status.code(), String::from_utf8_lossy(&output.stderr)));
        }
    }
    assert!(failures.is_empty(), "lineage guidance failures:\n{}", failures.join("\n"));
}
