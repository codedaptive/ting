use super::*;

pub(super) fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

pub(super) fn init_git(root: &Path) {
    git(root, &["init", "-q"]);
    for (path, content) in [
        ("inside/a.rs", "pub fn alpha() {}\n"),
        ("outside/b.rs", "pub fn beta() {}\n"),
    ] {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }
    git(root, &["add", "inside/a.rs", "outside/b.rs"]);
    git(
        root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    );
}

pub(super) fn project(partial: bool) -> TestProject {
    let nodes = [symbol(
        "alpha",
        NodeKind::Function,
        "alpha",
        "inside/a.rs",
        1,
    )];
    let files = [file_record("inside/a.rs", Language::Rust, 1)];
    let project = TestProject::with_rows("partial-folder", &nodes, &[], &files, true);
    init_git(project.root());
    if partial {
        git(project.root(), &["sparse-checkout", "set", "inside"]);
    }
    std::fs::write(project.root().join("inside/notes.md"), "not indexed\n").unwrap();
    project
}

pub(super) fn jj_field(field: u8, bytes: &[u8]) -> Vec<u8> {
    let mut result = vec![(field << 3) | 2];
    let mut len = bytes.len();
    while len >= 128 {
        result.push(u8::try_from(len & 127).unwrap() | 128);
        len >>= 7;
    }
    result.push(u8::try_from(len).unwrap());
    result.extend_from_slice(bytes);
    result
}

pub(super) fn tree_state(root: &Path, bytes: &[u8]) {
    let dir = root.join(".jj/working_copy");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("tree_state"), bytes).unwrap();
}
