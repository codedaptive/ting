use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_cold_build_resolves_calls_and_type_references_and_parks_only_the_failures", move || {
        let tree = temp_tree("index-resolution");
        let root = tree.root.join("repo");
        repository(&root);
        let store = build(&root, &tree.root.join("index.db"));

        assert_eq!(targets(&store, "load", EdgeKind::Calls), ["persist"]);
        assert_eq!(sources(&store, "persist", EdgeKind::Calls), ["load"]);
        assert_eq!(targets(&store, "render", EdgeKind::Calls), ["helper"], "through the import");
        assert_eq!(sources(&store, "helper", EdgeKind::Calls), ["render"]);
        assert_eq!(targets(&store, "render", EdgeKind::References), ["Widget"], "the parameter's type");
        assert_eq!(store.counts().unwrap().pending_references, 0);
        let swift = Some("Sources/App/Repo.swift".to_string());
        assert_eq!(parked_calls(&store, "load"), [("vanish".to_string(), swift, Some(Language::Swift))]);
        let ts = Some("web/app.ts".to_string());
        assert_eq!(parked_calls(&store, "render"), [("ghost".to_string(), ts, Some(Language::Typescript))]);
    });

    cases.check("rit_an_edit_one_file_sync_stores_what_a_cold_build_of_the_final_tree_does", move || {
        let tree = temp_tree("index-resolution-sync");
        let root = tree.root.join("repo");
        repository(&root);
        let store = build(&root, &tree.root.join("index.db"));
        // `render` moves down two lines and calls `helper` twice; `ghost` stays a failure.
        write(&root, "web/app.ts", &format!("// edited\n\n{}", APP.replace("return helper();", "helper();\n  return helper();")));
        let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.modified, ["web/app.ts"]);
        let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
            panic!("{:?}", result.extraction.resolution)
        };
        assert_eq!(run.counts.pending_references, 0, "{run:?}");

        let cold = build(&root, &tree.root.join("cold.db"));
        assert_eq!(snapshot(&store), snapshot(&cold));
        assert_eq!(store.counts().unwrap(), cold.counts().unwrap());
        assert_eq!(targets(&store, "render", EdgeKind::Calls), ["helper", "helper"]);
        assert_eq!(targets(&store, "load", EdgeKind::Calls), ["persist"]);
    });

    cases.check("rit_a_cold_build_reports_its_resolution_batch_by_batch", move || {
        let tree = temp_tree("index-resolution-progress");
        let root = tree.root.join("repo");
        repository(&root);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let mut resolving = Vec::new();
        let mut progress = |p: &IndexProgress| {
            if p.phase == IndexPhase::Resolving {
                resolving.push((p.current, p.total));
            }
        };
        let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut progress, None).unwrap();
        let ResolutionOutcome::Ran(run) = &result.resolution else {
            panic!("{:?}", result.resolution)
        };
        // `resolve_batch` 2: one report before the run, then one after each batch, more than the start and the end.
        assert!(resolving.len() > 2, "{resolving:?}");
        assert_eq!(resolving.first(), Some(&(0, result.references_stored)));
        assert_eq!(resolving.last().map(|r| r.0), Some(run.stats.total));
        assert!(resolving.windows(2).all(|w| w[0].0 < w[1].0), "the count only grows: {resolving:?}");
        assert!(resolving.iter().all(|r| r.1 == result.references_stored));
    });

    cases.check("rit_a_default_cold_build_reports_resolution_at_least_every_100_references", move || {
        const MAX_GAP: usize = 100;
        let tree = temp_tree("index-resolution-default-batch");
        let root = tree.root.join("repo");
        many_calls(&root, 4, 400);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let mut resolving = Vec::new();
        let mut progress = |p: &IndexProgress| {
            if p.phase == IndexPhase::Resolving {
                resolving.push(p.current);
            }
        };
        let options = IndexOptions { indexed_at: Some(1_000), threads: 2, ..IndexOptions::default() };
        let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut progress, None).unwrap();
        let ResolutionOutcome::Ran(run) = &result.resolution else {
            panic!("{:?}", result.resolution)
        };
        assert!(run.stats.total >= 1_600, "the fixture's calls were all tried: {run:?}");
        assert_eq!(resolving.first(), Some(&0), "{resolving:?}");
        assert!(
            resolving.windows(2).all(|w| w[1] <= w[0] + MAX_GAP),
            "a Resolving report at least every {MAX_GAP} references tried: {resolving:?}"
        );
        assert_eq!(resolving.last(), Some(&run.stats.total), "{resolving:?}");
    });

    cases.check("rit_a_cold_build_of_swift_in_batches_of_100_resolves_the_same_graph_as_one_batch", move || {
        let tree = temp_tree("index-resolution-swift-batches");
        let root = tree.root.join("repo");
        swift_hierarchy(&root, 60);
        let pending = Store::open_writer(&tree.root.join("pending.db")).unwrap();
        let options = IndexOptions { indexed_at: Some(1_000), threads: 2, resolve: false, ..IndexOptions::default() };
        let result = index_repo(&root, &pending, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        let prerequisites = pending.pending_references_after(0, 1_000_000, Some(true)).unwrap().len();
        let other = pending.pending_references_after(0, 1_000_000, Some(false)).unwrap().len();
        assert!(prerequisites > 200 && other > 200, "both passes cross the boundary: {prerequisites} {other}");

        let (one, one_stored, _, _) = build_swift(&root, &tree.root.join("one.db"), 1_000_000);
        let (batched, stored, total, reports) = build_swift(&root, &tree.root.join("batched.db"), 100);
        assert_eq!(stored, one_stored);
        assert_eq!(reports.first(), Some(&0), "{reports:?}");
        assert!(reports.windows(2).all(|w| w[0] <= w[1]), "{reports:?}");
        assert_eq!(reports.last(), Some(&total), "{reports:?}");
        let first_pass = reports.iter().filter(|&&c| c > 0 && c <= prerequisites).count();
        let second_pass = reports.iter().filter(|&&c| c > prerequisites).count();
        assert!(first_pass > 2 && second_pass > 2, "batches a pass {first_pass} {second_pass}: {reports:?}");

        let (graph, one_graph) = (snapshot(&batched), snapshot(&one));
        let differing: Vec<_> = graph.iter().zip(&one_graph).filter(|(a, b)| a != b).take(5).collect();
        assert!(graph.len() == one_graph.len() && differing.is_empty(), "first differing rows: {differing:?}");
        assert_eq!(references_left(&batched), references_left(&one));
        assert_eq!(batched.counts().unwrap(), one.counts().unwrap(), "references stored {stored}");
    });
}
