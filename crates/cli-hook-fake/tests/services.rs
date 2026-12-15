use cli_hook_api::contracts;
use cli_hook_fake::{Engine, Probes};
use std::path::Path;

#[test]
fn workspace_and_index() {
    let root = Path::new("/work");
    let mut probes = Probes::default();
    probes.workspaces.insert(root.into());
    probes.subs.push(root.join("api"));
    probes.initialized.insert(root.join("api"));
    contracts::probes(&probes, root);
}

#[test]
fn project_access() {
    let root = Path::new("/work");
    let engine = Engine { open: true, roots: vec![root.into()], ..Default::default() };
    contracts::engine(&engine, root);
    assert_eq!(engine.state.opens.get(), 2);
    assert_eq!(engine.state.closes.get(), 1);
}

#[test]
fn index_reads() {
    let engine = Engine { text: "Read {query}".into(), ..Default::default() };
    for prefix in ["Order", "A", "B", "C", "D", "E", "F"] {
        engine.state.matches.borrow_mut().push(search_api::SegmentMatch {
            name: format!("{prefix}StateMachine"), kind: shared_model::NodeKind::Class,
            file_path: "orders.ts".into(), start_line: 2,
        });
    }
    let state = engine.state.clone();
    contracts::index(Box::new(engine), Path::new("/work"), |row| (&row.name, &row.file_path), || state.closes.get() == 1);
}
