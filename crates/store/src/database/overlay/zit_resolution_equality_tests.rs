// codechi:test rit
//! The overlay write handle runs resolution's store calls as one index synced with the same changes does (server
//! spec rule 11, "Merged answers"), compared by content and order, never by row id.

mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::layer_file::OverrideCause;
    use crate::{HideCauses, LayeredStore, Store, StoreBatch};

    fn named_causes(rows: &[shared::UnresolvedReference]) -> HideCauses<i64> {
        rows.iter().map(|row| (row.row_id.unwrap(), BTreeSet::from([OverrideCause::Name(row.reference_name.clone())]))).collect()
    }

    fn stamped_edge(source: &str, target: &str, name: &str, line: u32) -> shared::Edge {
        let mut row = edge(source, target, EdgeKind::Calls, Some(line));
        row.column = Some(2);
        row.metadata = Some(serde_json::json!({"refName": name, "refKind": "calls"}).as_object().unwrap().clone());
        row
    }

    fn resurrect(store: &Store, row: &shared::Edge) -> shared::UnresolvedReference {
        let source = store.node_by_id(&row.source).unwrap().unwrap();
        let name = row.metadata.as_ref().unwrap()["refName"].as_str().unwrap();
        let mut result = reference(&row.source, name, &source.file_path);
        result.line = row.line.unwrap_or(0);
        result.column = row.column.unwrap_or(0);
        result.language = Some(source.language);
        result
    }

    fn resolution_seed(store: &Store) {
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1),
            node("c", "gamma", "c.ts", 1), node("d", "delta", "d.ts", 1)];
        let edges = [stamped_edge("b", "a", "alpha", 3), stamped_edge("c", "b", "beta", 4),
            stamped_edge("d", "c", "gamma", 5)];
        let refs = [reference("b", "missing", "b.ts"), reference("b", "missing", "b.ts"),
            reference("c", "alpha", "c.ts"), reference("c", "absent", "c.ts"),
            reference("d", "retry", "d.ts")];
        let files = [file("a.ts", "old"), file("b.ts", "b"), file("c.ts", "c"), file("d.ts", "d")];
        store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, references: &refs, files: &files }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&[pending[0].clone(), pending[4].clone()], &HideCauses::new()).unwrap(), 2);
    }

    fn replace_resolution_edges(store: &Store, rows: Vec<crate::ResolutionEdge>) {
        let ids: Vec<_> = rows.iter().map(|row| row.edge_id).collect();
        let refs: Vec<_> = rows.iter().map(|row| resurrect(store, &row.edge)).collect();
        let causes: HideCauses<i64> = ids.iter().zip(&refs).map(|(id, row)| (*id, BTreeSet::from([OverrideCause::Name(row.reference_name.clone())]))).collect();
        assert_eq!(store.replace_edges_with_references(&ids, &refs, &causes).unwrap(), ids.len());
    }

    fn resolve_pages(store: &Store, page: usize) -> (usize, usize) {
        let mut after = 0;
        let mut totals = (0, 0);
        loop {
            let rows = store.pending_references_after(after, page, None).unwrap();
            if rows.is_empty() { break; }
            after = rows.last().unwrap().row_id.unwrap();
            let (mut edges, mut resolved, mut failed) = (Vec::new(), Vec::new(), Vec::new());
            let mut causes = HideCauses::new();
            for row in rows {
                if row.reference_name == "missing" { continue; }
                causes.insert(row.row_id.unwrap(), BTreeSet::from([OverrideCause::Name(row.reference_name.clone())]));
                let matches = store.nodes_by_name(&row.reference_name).unwrap();
                match matches.as_slice() {
                    [target] => {
                        edges.push(stamped_edge(&row.from_node_id, &target.id, &row.reference_name, row.line));
                        resolved.push(row.row_id.unwrap());
                    }
                    [] => failed.push(row),
                    _ => panic!("fixture has ambiguous name"),
                }
            }
            let report = store.persist_resolve_batch(&edges, &resolved, &failed, &causes).unwrap();
            totals.0 += report.deleted;
            totals.1 += report.parked;
        }
        totals
    }

    fn resolve_changes(store: &Store) {
        let incoming = store.edges_in("a", &[]).unwrap();
        assert_eq!(incoming.len(), 1);
        assert_eq!(store.delete_edges_by_key(&[crate::EdgeKey::from(&incoming[0])], &HideCauses::from([(crate::EdgeKey::from(&incoming[0]), BTreeSet::from([OverrideCause::Name("alpha".into())]))])).unwrap(), 1);
        let refs: Vec<_> = incoming.iter().map(|row| resurrect(store, row)).collect();
        store.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
        let nodes = [node("z", "renamed", "a.ts", 1), node("e", "alpha", "e.ts", 1)];
        let files = [file("a.ts", "new"), file("e.ts", "e")];
        let edges = [stamped_edge("d", "e", "alpha", 6)];
        store.replace_file_rows(&["a.ts"], &StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() }).unwrap();

        let watermark = store.max_edge_id().unwrap();
        let target_rows = store.resolution_edges_by_target_name(&["alpha", "beta"], 500, Some(watermark)).unwrap();
        assert_eq!(target_rows.len(), 2);
        replace_resolution_edges(store, target_rows);
        let language_rows = store.resolution_edges_by_source_language(shared::Language::Typescript).unwrap();
        assert_eq!(language_rows.len(), 1);
        replace_resolution_edges(store, language_rows);
        assert_eq!(store.requeue_parked_references_by_language(shared::Language::Typescript, Some(&["retry"]), &BTreeSet::from([OverrideCause::ModuleConfigurationFile("Cargo.toml".into())])).unwrap().0, 1);

        assert_eq!(resolve_pages(store, 2), (5, 2));
        let kinds = [shared::ReferenceKind::Edge(EdgeKind::Calls)];
        assert_eq!(store.failed_references_named(&["missing"]).unwrap().len(), 1);
        assert_eq!(store.failed_references_from_nodes(&["b"], &kinds).unwrap().len(), 1);
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].reference_name, "missing");
        assert_eq!(store.park_references(&pending, &named_causes(&pending)).unwrap(), 1);
        assert_eq!(store.failed_references_named(&["missing"]).unwrap().len(), 2);
    }

    fn edge_set(rows: Vec<shared::Edge>) -> std::collections::BTreeSet<(String, String, String)> {
        rows.into_iter().map(|row| (row.source, row.target, row.kind.as_str().to_owned())).collect()
    }

    fn edge_list(rows: Vec<shared::Edge>) -> Vec<(String, String, String)> {
        rows.into_iter().map(|row| (row.source, row.target, row.kind.as_str().to_owned())).collect()
    }

    fn clear_reference_ids(mut rows: Vec<shared::UnresolvedReference>) -> Vec<shared::UnresolvedReference> {
        for row in &mut rows { row.row_id = None; }
        rows
    }

    fn impact(store: &Store, id: &str) -> std::collections::BTreeSet<(String, String, String)> {
        let mut visited = std::collections::BTreeSet::new();
        let mut edges = std::collections::BTreeSet::new();
        let mut todo = vec![id.to_owned()];
        while let Some(target) = todo.pop() {
            if !visited.insert(target.clone()) { continue; }
            let incoming = store.edges_in(&target, &[]).unwrap();
            todo.extend(incoming.iter().map(|row| row.source.clone()));
            edges.extend(edge_set(incoming));
        }
        edges
    }

    fn assert_resolution_equal(full: &Store, handle: &Store, ids: &[&str]) {
        let kinds = [shared::ReferenceKind::Edge(EdgeKind::Calls)];
        assert_eq!(handle.counts().unwrap().pending_references, full.counts().unwrap().pending_references);
        assert_eq!(handle.failed_references_from_nodes(ids, &kinds).unwrap().len(), full.failed_references_from_nodes(ids, &kinds).unwrap().len());
        assert_eq!(
            clear_reference_ids(handle.failed_references_from_nodes(ids, &kinds).unwrap()),
            clear_reference_ids(full.failed_references_from_nodes(ids, &kinds).unwrap()),
            "failed references from nodes"
        );
        let named = |store: &Store| {
            let mut rows = store.failed_references_named(&["missing", "absent", "retry", "alpha", "target"]).unwrap();
            for (row, _) in &mut rows { row.row_id = None; }
            rows
        };
        assert_eq!(named(handle), named(full), "failed references named");
        let (mut handle_after, mut full_after) = (0, 0);
        loop {
            let handle_rows = handle.pending_references_after(handle_after, 2, None).unwrap();
            let full_rows = full.pending_references_after(full_after, 2, None).unwrap();
            handle_after = handle_rows.last().map_or(handle_after, |row| row.row_id.unwrap());
            full_after = full_rows.last().map_or(full_after, |row| row.row_id.unwrap());
            let done = handle_rows.is_empty() && full_rows.is_empty();
            assert_eq!(clear_reference_ids(handle_rows), clear_reference_ids(full_rows), "pending references page");
            if done { break; }
        }
        for id in ids {
            let clean = |store: &Store| {
                let mut rows = store.references_from(id, &kinds).unwrap();
                for row in &mut rows { row.row_id = None; }
                rows
            };
            assert_eq!(clean(handle), clean(full), "references of {id}");
            assert_eq!(edge_set(handle.edges_in(id, &[]).unwrap()), edge_set(full.edges_in(id, &[]).unwrap()), "callers of {id}");
            assert_eq!(edge_set(handle.edges_out(id, &[]).unwrap()), edge_set(full.edges_out(id, &[]).unwrap()), "callees of {id}");
            assert_eq!(edge_list(handle.edges_in(id, &[]).unwrap()), edge_list(full.edges_in(id, &[]).unwrap()), "ordered callers of {id}");
            assert_eq!(edge_list(handle.edges_out(id, &[]).unwrap()), edge_list(full.edges_out(id, &[]).unwrap()), "ordered callees of {id}");
            assert_eq!(impact(handle, id), impact(full, id), "impact of {id}");
        }
    }

    #[test]
    fn zit_resolution_duplicate_base_rows_across_pages() {
        let (dir, base) = writer("resolution-duplicate-pages");
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        let nodes = [node("source", "source", "source.ts", 1), node("target", "target", "target.ts", 1)];
        let refs = [reference("source", "target", "source.ts"), reference("source", "target", "source.ts")];
        for store in [&base, &full] {
            store.write_batch(&StoreBatch { nodes: &nodes, references: &refs, ..Default::default() }).unwrap();
        }
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert_eq!(resolve_pages(&full, 1), (2, 0));
        assert_eq!(full.counts().unwrap().pending_references, 0);
        assert_eq!(resolve_pages(&handle, 1), (2, 0));
        assert_resolution_equal(&full, &handle, &["source", "target"]);
    }

    #[test]
    fn zit_resolution_overlay_row_matches_base_key() {
        let (dir, base) = writer("resolution-overlay-duplicate");
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        let nodes = [node("source", "source", "source.ts", 1), node("target", "target", "target.ts", 1)];
        let refs = [reference("source", "target", "source.ts")];
        for store in [&base, &full] {
            store.write_batch(&StoreBatch { nodes: &nodes, references: &refs, ..Default::default() }).unwrap();
        }
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        for store in [&full, &handle] {
            store.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
            assert_eq!(store.pending_references_after(0, 2, None).unwrap().len(), 2);
        }
        assert_resolution_equal(&full, &handle, &["source", "target"]);
        assert_eq!(resolve_pages(&full, 2), (2, 0));
        assert_eq!(full.counts().unwrap().pending_references, 0);
        assert_eq!(resolve_pages(&handle, 2), (2, 0));
        assert_resolution_equal(&full, &handle, &["source", "target"]);
    }

    #[test]
    fn zit_resolution_target_order_matches_single_index() {
        let (dir, base) = writer("resolution-target-order");
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        let nodes = [node("source", "source", "source.ts", 1), node("base", "target", "z.ts", 1)];
        let edges = [stamped_edge("source", "base", "target", 1)];
        for store in [&base, &full] {
            store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, ..Default::default() }).unwrap();
        }
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let nodes = [node("overlay", "target", "a.ts", 1)];
        let edges = [stamped_edge("source", "overlay", "target", 2)];
        for store in [&full, &handle] {
            store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, ..Default::default() }).unwrap();
        }
        let expected = vec![("source", "base", "calls"), ("source", "overlay", "calls")];
        for store in [&full, &handle] {
            let rows = store.resolution_edges_by_target_name(&["target"], 500, None).unwrap();
            let actual: Vec<_> = rows.iter().map(|row| (row.edge.source.as_str(), row.edge.target.as_str(), row.edge.kind.as_str())).collect();
            assert_eq!(actual, expected);
            replace_resolution_edges(store, rows);
        }
        assert_resolution_equal(&full, &handle, &["source", "base", "overlay"]);
    }

    #[test]
    fn zit_resolution_equality_after_shadow_and_rebind() {
        let (dir, base) = writer("resolution-equality");
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        resolution_seed(&base);
        resolution_seed(&full);
        let base_path = base.path().to_path_buf();
        let base_counts = base.counts().unwrap();
        let base_edges = edge_set(base.edges_of_kind(&[]).unwrap());
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert_resolution_equal(&full, &handle, &["a", "b", "c", "d"]);
        resolve_changes(&full);
        resolve_changes(&handle);
        assert_resolution_equal(&full, &handle, &["a", "b", "c", "d", "e", "z"]);
        let kinds = [shared::ReferenceKind::Edge(EdgeKind::Calls)];
        for id in ["a", "b", "c", "d", "e", "z"] {
            assert_eq!(edge_set(handle.edges_in(id, &[]).unwrap()), edge_set(full.edges_in(id, &[]).unwrap()), "callers of {id}");
            assert_eq!(edge_set(handle.edges_out(id, &[]).unwrap()), edge_set(full.edges_out(id, &[]).unwrap()), "callees of {id}");
            assert_eq!(impact(&handle, id), impact(&full, id), "impact of {id}");
            let clean = |store: &Store| {
                let mut rows = store.references_from(id, &kinds).unwrap();
                for row in &mut rows { row.row_id = None; }
                rows
            };
            assert_eq!(clean(&handle), clean(&full), "references of {id}");
        }
        assert_eq!(edge_set(full.edges_in("e", &[]).unwrap()), edge_set(vec![
            stamped_edge("b", "e", "alpha", 3), stamped_edge("c", "e", "alpha", 1), stamped_edge("d", "e", "alpha", 6)]));
        for store in [&full, &handle] {
            assert_eq!(store.counts().unwrap().pending_references, 0);
            assert_eq!(store.failed_references_from_nodes(&["a", "b", "c", "d", "e", "z"], &kinds).unwrap().len(), 4);
        }
        let base = Store::open_reader(&base_path).unwrap();
        assert_eq!(base.counts().unwrap(), base_counts);
        assert_eq!(edge_set(base.edges_of_kind(&[]).unwrap()), base_edges);
    }
}
