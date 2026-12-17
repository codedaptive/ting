#[path = "answers/fixture.rs"]
mod fixture;
use fixture::{fixture, rows};

#[test]
fn cycle_excludes_each_pair() {
    for link in [("b", "a"), ("c", "b"), ("c", "a")] {
        let (g, mut u) = fixture(&[("a", "b"), ("a", "c"), ("b", "c"), link]);
        u.public.insert("b".into());
        u.forwards.insert("b".into(), 3);
        let r = rows(&g, &u);
        let entries = r.as_array().unwrap();
        assert!(entries.iter().any(|row| row["evidence"]["cycle"].is_array()));
        assert!(!entries.iter().any(|row| row["kind"] == "around"));
    }
}

#[test]
fn test_copy_in_one_crate() {
    let (mut g, mut u) = fixture(&[("lib", "copy")]);
    g.nodes.get_mut("copy").unwrap().file_path = "lib/tests/copy.rs".into();
    u.folders.insert("lib/tests/copy.rs".into(), "lib".into());
    u.tests.insert("lib/tests/copy.rs".into());
    for id in ["lib", "copy"] {
        u.bodies.insert(id.into(), ("digest".into(), 25));
    }
    let r = rows(&g, &u);
    assert_eq!(r[0]["kind"], "duplicate");
    assert_eq!(r[0]["evidence"]["class"], "test/library");
    assert_eq!(r[0]["evidence"]["places"].as_array().unwrap().len(), 2);
}

#[test]
fn local_callback_blocks_move() {
    let (mut g, mut u) = fixture(&[("caller", "predicate"), ("local", "predicate")]);
    u.public.insert("predicate".into());
    u.folders.insert("local/f.py".into(), "predicate".into());
    g.edges[1].0.kind = shared_model::EdgeKind::Imports;
    assert_eq!(rows(&g, &u)[0]["kind"], "misplaced");
    u.identifiers.insert("local".into(), ["predicate".into()].into());
    assert_eq!(rows(&g, &u), serde_json::json!([]));
}

#[test]
fn same_line_uses_keep_their_columns() {
    let (mut g, mut u) = fixture(&[("app", "api"), ("app", "api"), ("app", "api")]);
    u.public.insert("api".into());
    for (edge, column) in g.edges.iter_mut().zip([17, 4, 4]) {
        edge.0.column = Some(column);
    }
    let row = &rows(&g, &u)[0];
    assert_eq!(row["weight"], 2);
    let sites = &row["evidence"]["callers"];
    assert_eq!(sites[0]["column"], 4);
    assert_eq!(sites[1]["column"], 17);
    g.edges.reverse();
    assert_eq!(rows(&g, &u)[0], *row);
}

#[test]
fn manifest_cycle_names_the_use() {
    let (mut g, mut u) = fixture(&[("a", "b"), ("b", "a")]);
    u.dependencies.insert("a".into(), ["b".into()].into());
    u.dependencies.insert("b".into(), ["a".into()].into());
    g.edges[1].0.kind = shared_model::EdgeKind::Imports;
    u.imports_at.insert("b/f.py".into(), [3].into());
    let closing = &rows(&g, &u)[0]["evidence"]["closing"];
    assert_eq!(closing["site"]["file"], "b/f.py");
    assert_eq!(closing["site"]["line"], 3);
}

#[test]
fn selection_by_folder_or_package() {
    let (g, mut u) = fixture(&[("app", "pkg/lib")]);
    u.names.get_mut("pkg/lib").unwrap().insert("@app/library".into());
    u.public.insert("pkg/lib".into());
    for name in ["pkg/lib/", "@app/library", "@app/library/"] {
        assert_eq!(fixture::answer(&g, &u, &[name.into()], true)["total"], 1);
    }
    assert_eq!(fixture::answer(&g, &u, &["unknown".into()], true)["total"], 0);
}

#[test]
fn an_import_can_close_either_end_of_a_manifest_cycle() {
    let (mut g, mut u) = fixture(&[("a", "b")]);
    u.dependencies.insert("a".into(), ["b".into()].into());
    u.dependencies.insert("b".into(), ["a".into()].into());
    g.edges[0].0.kind = shared_model::EdgeKind::Imports;
    let evidence = &rows(&g, &u)[0]["evidence"];
    assert_eq!(evidence["chain"], serde_json::json!(["b", "a", "b"]));
    assert_eq!(evidence["closing"]["from"], "a");
    assert_eq!(evidence["closing"]["to"], "b");
    assert_eq!(evidence["closing"]["site"]["file"], "a/f.py");
}

#[test]
fn only_the_test_owner_compiles_a_test_call() {
    let (g, mut u) = fixture(&[("consumer", "app"), ("app", "helper")]);
    u.public.insert("helper".into());
    u.tests.insert("app/f.py".into());
    let row = &rows(&g, &u)[0];
    assert_eq!(row["kind"], "misplaced");
    assert_eq!(row["weight"], 1);
    assert_eq!(row["evidence"]["destination"], "app");
    assert_eq!(row["evidence"]["callers"][0]["test"], true);
}
