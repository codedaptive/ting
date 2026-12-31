// codechi:test zit
use ::cli_support::index_commands::resolve_project_path;
use ::shared::test_repo::{git, TempDir};
use ::store::location::database_path;
use ::store::Store;

#[test]
fn zit_layered_checkout_never_adopts_an_index_above_its_git_root() {
    let tmp = TempDir::new("cli-layered-project-path");
    let ancestor = tmp.join("ancestor");
    let layered = ancestor.join("layered");
    let flat = ancestor.join("flat");
    for repo in [&layered, &flat] {
        std::fs::create_dir_all(repo.join("src")).unwrap();
        git(repo, &["init", "-q", "-b", "main"]);
        git(repo, &["config", "ccvcslib.trunk", "main"]);
        git(repo, &["commit", "-q", "--allow-empty", "-m", "base"]);
    }
    git(&layered, &["checkout", "-q", "-b", "child"]);
    git(&layered, &["config", "branch.child.ccvcslibparent", "main"]);
    let db = database_path(&ancestor);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    Store::open_writer(&db).unwrap().close().unwrap();

    let mut failures = Vec::new();
    for (case, path, cwd, expected, build_layered_index) in [
        ("layered child, no index inside", None, layered.join("src"), layered.join("src"), false),
        ("layered child, path operand", Some("src"), layered.clone(), layered.join("src"), false),
        ("one-level child keeps the ancestor", None, flat.join("src"), ancestor.clone(), false),
        ("layered root index", None, layered.join("src"), layered.clone(), true),
    ] {
        if build_layered_index {
            let db = database_path(&layered);
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            Store::open_writer(&db).unwrap().close().unwrap();
        }
        if std::panic::catch_unwind(|| assert_eq!(resolve_project_path(path, &cwd), expected, "{case}")).is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
