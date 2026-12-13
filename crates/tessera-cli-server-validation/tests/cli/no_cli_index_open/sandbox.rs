//! Repository setup, sandboxed invocation and status comparisons.
use super::*;

/// Whether `stdout` is one JSON object whose `accepted` list is exactly `["src/a.rs"]`, in whatever print style.
pub(super) fn accepts_a_rs(stdout: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(stdout).is_ok_and(|value| value["accepted"] == serde_json::json!(["src/a.rs"]))
}

pub(super) fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

pub(super) fn commit(root: &Path, source: &str, message: &str) {
    std::fs::write(root.join("src/a.rs"), source).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", message]);
}

/// Denies reading the data of, and writing, every file under `root`'s index folder, except its `.gitignore`, which git
/// reads for a status and which is no part of the index.
pub(super) fn profile(root: &Path) -> String {
    let index = root.join(DEFAULT_INDEX_DIR);
    format!(
        "(version 1)(allow default)(deny file-read-data file-write* (subpath \"{}\"))\
         (allow file-read-data (literal \"{}\"))",
        index.display(),
        index.join(".gitignore").display()
    )
}

/// The binary with `args`, optional stdin and extra environment, inside the sandbox.
pub(super) fn sandboxed(server: &Server, root: &Path, profile: &str, args: &[&str], env: &[(&str, &str)], stdin: Option<&str>) -> Output {
    let plain = server.command(root);
    let mut command = Command::new(SANDBOX_EXEC);
    command.args(["-p", profile]).arg(plain.get_program()).args(args).current_dir(root);
    for (key, value) in plain.get_envs() {
        match value {
            Some(value) => command.env(key, value),
            None => command.env_remove(key),
        };
    }
    command.envs(env.iter().copied());
    if let Some(input) = stdin {
        command.env_remove("CCTING_NO_PROMPT_HOOK").env_remove("CCTING_PROMPT_HOOK");
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        if let Err(e) = child.stdin.take().unwrap().write_all(input.as_bytes()) {
            // If the command has already exited when this write runs, it fails with BrokenPipe; its output is checked.
            assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "stdin write: {e}");
        }
        child.wait_with_output().unwrap()
    } else {
        command.output().unwrap()
    }
}

pub(super) fn assert_project_path(path: &str, root: &Path, canonical: &Path) {
    assert!(path == root.to_str().unwrap() || path == canonical.to_str().unwrap(), "unexpected project path: {path}");
}

pub(super) fn assert_text_status(text: &str, root: &Path, canonical: &Path, expected: &str) {
    let project = text.lines().find_map(|line| line.strip_prefix("Project: ")).unwrap();
    assert_project_path(project, root, canonical);
    let kinds: Vec<_> =
        text.split_once("Nodes by Kind:\n").unwrap().1.lines().take_while(|line| !line.is_empty()).collect();
    assert_eq!(kinds, KIND_ROWS);
    assert_eq!(masked_status_text(text), expected);
}

pub(super) fn assert_json_status(text: &str, root: &Path, canonical: &Path, expected: &serde_json::Value) {
    let actual: serde_json::Value = serde_json::from_str(text).unwrap();
    let project = actual["projectPath"].as_str().unwrap();
    assert_project_path(project, root, canonical);
    assert_eq!(actual["indexPath"].as_str().unwrap(), Path::new(project).join(DEFAULT_INDEX_DIR).to_str().unwrap());
    let masked: serde_json::Value = serde_json::from_str(&masked_status_json(text)).unwrap();
    assert_eq!(&masked, expected);
    assert_eq!(masked.to_string(), expected.to_string());
}
