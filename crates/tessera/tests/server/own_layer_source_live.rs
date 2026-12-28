// codechi:test zit
use crate::own_layer_published::publish;
use ::builder::BuilderRequest;
use ::cli_host::open_project_over_chain;
use ::shared::test_repo::{git, TempDir};
use ::tool_support::project::with_indexed_project;
use std::path::{Path, PathBuf};

fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

struct Fixture {
    _tree: TempDir,
    state: TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new(kind: &str) -> Self {
        let tree = TempDir::new("live-own-source");
        let state = TempDir::new("live-own-source-state");
        let main = tree.path.join("main");
        write(&main, "inside/a.rs", "pub fn original_inside() {}\n");
        write(&main, "outside/b.rs", "pub fn layer_outside() { let _ = 1; }\n");
        git(&main, &["init", "-q", "-b", "main"]);
        git(&main, &["config", "ccvcslib.trunk", "main"]);
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "main"]);

        let root = match kind {
            "git-sparse" | "git-plain" => {
                git(&main, &["checkout", "-q", "-b", "feature"]);
                git(&main, &["config", "branch.feature.ccvcslibparent", "main"]);
                main.clone()
            }
            "wuji" | "wuji-request" => {
                if kind == "wuji-request" {
                    git(&main, &["branch", "zone", "main"]);
                    git(&main, &["config", "branch.zone.ccvcslibparent", "main"]);
                }
                let root = tree.path.join("worktree");
                let parent = if kind == "wuji-request" { "zone" } else { "main" };
                git(&main, &["worktree", "add", "-q", "-b", "layer", root.to_str().unwrap(), parent]);
                git(&main, &["config", "branch.layer.ccvcslibparent", parent]);
                root
            }
            _ => panic!("unknown fixture {kind}"),
        };
        let sparse = kind != "git-plain";
        if sparse {
            git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
        }
        write(&root, "outside/b.rs", "pub fn layer_outside() {}\n");
        write(&root, "outside/new.rs", "pub fn layer_new() {}\n");
        git(&root, &["add", "--sparse", "outside/b.rs", "outside/new.rs"]);
        git(&root, &["commit", "-q", "-m", "layer outside"]);
        if sparse {
            git(&root, &["sparse-checkout", "reapply"]);
            assert!(!root.join("outside/b.rs").exists());
            assert!(!root.join("outside/new.rs").exists());
        } else {
            assert!(root.join("outside/b.rs").exists());
        }
        assert_eq!(::repo_state::has_no_chain(&::repo_state::GitVcs::default(), &root).unwrap(), false, "{kind}");
        publish(&state.path, BuilderRequest::Init {
            id: 1, root: root.to_str().unwrap().into(), folder: None,
        });
        Self { _tree: tree, state, root }
    }
}

#[cfg(unix)]
fn live_tools_read_outside(kind: &str) {
    use crate::cli_server::Server;
    use crate::process_slot::process_slot;
    use serde_json::{json, Value};
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let _slot = process_slot(false);
    let fixture = Fixture::new(kind);
    let handle = open_project_over_chain(&fixture.state.path, &fixture.root, None).unwrap();
    with_indexed_project(handle.as_ref(), |project| {
        let hits = project.search_nodes("layer_outside", &[], 10).unwrap();
        assert!(hits.iter().any(|hit| hit.node.name == "layer_outside"), "{kind}: outside symbol missing from graph");
    }).unwrap();

    let server = Server::new(fixture.state.path.clone());
    let started = server.command(&fixture.root).env_remove("CCTING_DIR")
        .env("CCTING_NO_WATCH", "1").args(["status", "-j"]).output().unwrap();
    assert!(started.status.success(), "{}", String::from_utf8_lossy(&started.stderr));
    let lock: Value = serde_json::from_slice(&std::fs::read(fixture.state.path.join("server.pid")).unwrap()).unwrap();
    let mut writer = UnixStream::connect(lock["socketPath"].as_str().unwrap()).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "launchDir": fixture.root, "focus": [], "tools": ""})).unwrap();
    let mut failures = Vec::new();
    for (id, name, args) in [
        (1, "explore", json!({"projectPath": fixture.root, "query": "layer_outside"})),
        (2, "node", json!({"projectPath": fixture.root, "symbol": "layer_outside", "includeCode": true})),
    ] {
        writeln!(writer, "{}", json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}})).unwrap();
        line.clear();
        reader.read_line(&mut line).unwrap();
        let answer: Value = serde_json::from_str(&line).unwrap();
        let text = answer["result"]["content"][0]["text"].as_str().unwrap_or("");
        if answer["id"] != id || answer["result"]["isError"] == true || !text.contains("pub fn layer_outside() {}") {
            failures.push(format!("{name}: {answer}"));
        }
    }
    assert!(failures.is_empty(), "{kind}: {}", failures.join("\n"));
}

#[cfg(unix)]
macro_rules! live_case {
    ($name:ident, $kind:literal) => {
        #[test]
        fn $name() {
            live_tools_read_outside($kind);
        }
    };
}

#[cfg(unix)]
live_case!(zit_live_wuji_linked_worktree_reads_outside, "wuji");
#[cfg(unix)]
live_case!(zit_live_git_sparse_worktree_reads_outside, "git-sparse");
#[cfg(unix)]
live_case!(zit_live_plain_git_checkout_reads_through_the_owned_reader, "git-plain");
#[cfg(unix)]
live_case!(zit_live_sparse_wuji_folder_reads_outside, "wuji-request");

#[test]
fn zit_open_handle_reads_held_path_from_disk() {
    let fixture = Fixture::new("git-sparse");
    write(&fixture.root, "inside/a.rs", "pub fn dirty_inside() {}\n");
    let handle = open_project_over_chain(&fixture.state.path, &fixture.root, None).unwrap();
    let bytes = with_indexed_project(handle.as_ref(), |project| {
        project.file_source().read_file(&fixture.root.join("inside/a.rs"), 1024).unwrap().bytes
    }).unwrap();
    assert_eq!(bytes.as_deref(), Some(&b"pub fn dirty_inside() {}\n"[..]));
}

#[test]
fn zit_cached_open_handle_reads_head_after_commit() {
    let fixture = Fixture::new("git-sparse");
    let handle = open_project_over_chain(&fixture.state.path, &fixture.root, None).unwrap();
    let read = || with_indexed_project(handle.as_ref(), |project| {
        project.file_source().read_file(&fixture.root.join("outside/b.rs"), 1024).ok().and_then(|file| file.bytes)
    }).unwrap();
    let before = read();
    write(&fixture.root, "outside/b.rs", "pub fn updated_outside() {}\n");
    git(&fixture.root, &["add", "--sparse", "outside/b.rs"]);
    git(&fixture.root, &["commit", "-q", "-m", "update outside"]);
    git(&fixture.root, &["sparse-checkout", "reapply"]);
    assert!(!fixture.root.join("outside/b.rs").exists());
    let after = read();
    assert_eq!(
        (before.as_deref(), after.as_deref()),
        (Some(&b"pub fn layer_outside() {}\n"[..]), Some(&b"pub fn updated_outside() {}\n"[..])),
    );
}

#[test]
fn zit_diagnose_the_owned_source_for_an_outside_cone_path_in_a_git_sparse_folder() {
    use ::repo_state::{held_in_folder, GitVcs, OwnedLayerFileSource, Revision, Vcs};
    use ::server_core::projects::ProjectHandle;
    use ::shared::{FileSource, HeldPaths, RevisionFileSource};
    use ::source_files::DiskFileSource;
    use std::sync::Arc;

    let fixture = Fixture::new("git-sparse");
    let handle = open_project_over_chain(&fixture.state.path, &fixture.root, None).unwrap();
    let project_root = with_indexed_project(handle.as_ref(), |project| project.root().to_path_buf()).unwrap();
    let path = project_root.join("outside/b.rs");
    let vcs = Arc::new(GitVcs::default());
    let git = vcs.clone();
    let commit_root = fixture.root.clone();
    let commit = Arc::new(move |head: Option<&Revision>, read: &mut dyn FnMut(&dyn FileSource)| {
        read(&RevisionFileSource::new(
            &*git, &commit_root, head, Some(HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
        ));
    });
    let owned = OwnedLayerFileSource::new(vcs.clone(), fixture.root.clone(), Arc::new(DiskFileSource), commit);
    let head = vcs.revision(&fixture.root).unwrap();
    let revision = RevisionFileSource::new(
        &*vcs, &fixture.root, Some(&head), Some(HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
    );
    let held = held_in_folder(vcs.clone(), &fixture.root)("outside/b.rs");
    let owned_metadata = owned.symlink_metadata(&path).map(|metadata| metadata.size);
    let owned_canonical = owned.canonicalize(&path);
    let (live_metadata, live_canonical) = with_indexed_project(handle.as_ref(), |project| {
        let files = project.file_source();
        (files.symlink_metadata(&path).map(|metadata| metadata.size), files.canonicalize(&path))
    }).unwrap();
    let (record_hash, stale) = with_indexed_project(handle.as_ref(), |project| {
        let record = project.graph().store().file_by_path("outside/b.rs").unwrap();
        let stale = ::tool_support::handlers::xiu::is_stale(project.file_source(), record.as_ref(), &path);
        (record.map(|record| record.content_hash), stale)
    }).unwrap();
    let lines = [
        format!("record content_hash outside/b.rs: {record_hash:?}"),
        format!("HEAD text hash: {}", ::source_files::hash_content("pub fn layer_outside() {}\n")),
        format!("trunk text hash: {}", ::source_files::hash_content("pub fn layer_outside() { let _ = 1; }\n")),
        format!("is_stale through the live file_source: {stale}"),
        format!("cli-host root: {}", fixture.root.display()),
        format!("project root: {}", project_root.display()),
        format!("canonical root: {}", std::fs::canonicalize(&fixture.root).unwrap().display()),
        format!("held verdict outside/b.rs: {held:?}"),
        format!("owned symlink_metadata: {owned_metadata:?}"),
        format!("owned canonicalize: {owned_canonical:?}"),
        format!("live file_source symlink_metadata: {live_metadata:?}"),
        format!("live file_source canonicalize: {live_canonical:?}"),
        format!("commit symlink_metadata: {:?}", revision.symlink_metadata(&path).map(|metadata| metadata.size)),
        format!("commit canonicalize: {:?}", revision.canonicalize(&path)),
    ]
    .join("\n");
    println!("{lines}");
    assert_eq!(project_root, fixture.root, "{lines}");
    assert_eq!(held, ::repo_state::HeldVerdict::NotHeld, "{lines}");
    let size = "pub fn layer_outside() {}\n".len() as u64;
    assert_eq!((owned_metadata.ok(), live_metadata.ok()), (Some(size), Some(size)), "{lines}");
    assert_eq!((owned_canonical.ok(), live_canonical.ok()), (Some(path.clone()), Some(path.clone())), "{lines}");
}
