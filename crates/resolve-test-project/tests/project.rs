use resolve_test_project::TempProject;

#[test]
fn roots_are_isolated_and_removed_with_their_index() {
    let first = TempProject::new("same", |path| path.to_owned());
    let second = TempProject::new("same", |_| ());
    let path = first.root();
    assert!(path.is_absolute() && path.is_dir());
    assert!(!first.store.starts_with(&path));
    first.write("src/a", "original");
    first.write("src/a", "updated");
    assert_eq!(std::fs::read_to_string(path.join("src/a")).unwrap(), "updated");
    assert!(!second.root().join("src/a").exists());
    std::fs::create_dir(&first.store).unwrap();
    let index = first.store.clone();
    drop(first);
    assert!(!path.exists() && !index.exists());
    assert!(second.root().is_dir());
}

#[test]
fn calls_and_files_form_one_batch_per_path() {
    for size in [0, 2] {
        let mut paths = Vec::new();
        let project = resolve_test_project::call_project(size, |_| (), |_, batch| {
            assert_eq!(batch.files.len(), 1);
            let path = &batch.files[0].path;
            paths.push(path.clone());
            assert_eq!(batch.nodes.len(), 2);
            assert_eq!(batch.nodes[1].name, "helper");
            assert!(batch.nodes.iter().all(|n| &n.file_path == path));
            let rows = batch.references;
            assert_eq!(rows.len(), size as usize * 2);
            assert!(rows.chunks_exact(2).all(|r| r[0].reference_name == "helper" && r[1].reference_name == "missing"));
            Ok(())
        });
        assert_eq!(paths, ["a.ts", "b.ts"]);
        for path in paths {
            let text = std::fs::read_to_string(project.root().join(path)).unwrap();
            assert_eq!(text.matches("helper(); missing();").count(), size as usize);
        }
    }
}

#[test]
fn disk_paths_distinguish_existence_from_readability() {
    use resolve_base_model::context::ResolutionContext;
    let disk = resolve_test_project::DiskFake::new("/project", &[("../config".into(), "x".into())], &["empty"]);
    assert!(disk.is_directory("empty") && disk.file_exists("empty"));
    assert!(!disk.file_exists("../config"));
    assert_eq!(disk.read_file("../config").as_deref(), Some("x"));
    assert_eq!(disk.project_root().unwrap(), std::path::Path::new("/project"));
}

#[test]
fn disk_fixture_reads_the_index_and_loose_files() {
    use resolve_base_model::{context::ResolutionContext, test_support::node};
    use shared_model::{Language, NodeKind};
    let mut ctx = resolve_test_project::DiskFake::new("/project", &[("config", "x".into())], &[]);
    ctx.files.add_file("src/main.cbl", "module\r\n");
    ctx.files.add_node(node("m", NodeKind::Module, "Main", "app.Main", "src/main.cbl", Language::Cobol, 1));
    resolve_base_model::contract::resolution_context(&ctx);
    ctx.files.record_unresolved_supertype("m", "Other");
    assert_eq!(ctx.supertype_generation(), 1);
    assert_eq!(ctx.get_unresolved_supertype_names("m"), ["Other"]);
}

#[test]
fn a_failed_batch_stops_the_fixture_and_removes_the_project() {
    let mut index = None;
    let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        resolve_test_project::call_project(1, |path| index = Some(path.to_owned()), |_, _| {
            Err::<(), _>(graph_data::GraphError::ReadOnly)
        });
    })).unwrap_err();
    assert!(error.downcast_ref::<String>().unwrap().contains("seed call project"));
    assert!(!index.unwrap().parent().unwrap().exists());
}
