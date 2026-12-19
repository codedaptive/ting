// codechi:test rit
use std::collections::BTreeMap;

use persistence_kit::TypedValue;
use shared::{Language, NodeKind};
use crate::database::test_store::{file, node, writer};
use crate::{CountReads, LayeredStore, Store, StoreBatch, StoreError};

mod integration {
    use super::*;

    #[test]
    fn zit_overlay_write_refreshes_parsed_counts() {
        let (dir, base) = writer("parsed-counts-refresh");
        base.write_batch(&StoreBatch { files: &[file("a.ts", "old")], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(layer.parsed_file_counts().unwrap(), [(Language::Typescript, 1, 0)]);
        let mut parsed = file("a.ts", "new");
        parsed.node_count = 2;
        layer.overlay.write_batch(&StoreBatch { files: &[parsed], ..Default::default() }).unwrap();
        assert_eq!(layer.parsed_file_counts().unwrap(), [(Language::Typescript, 1, 1)]);
    }

    #[test]
    fn zit_shadowed_low_node_counts_subtract_only_symbol_parsed_files() {
        let (dir, base) = writer("parsed-counts-shadowed-symbol");
        let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
        let hidden_symbol_file = file("hidden-symbol.ts", "old");
        let hidden_file_node_file = file("hidden-file-node.ts", "old");
        let mut retained = file("retained.ts", "base");
        retained.node_count = 2;
        let symbol = node("hidden-symbol", "symbol", "hidden-symbol.ts", 1);
        let mut file_node = node("hidden-file", "file", "hidden-file-node.ts", 1);
        file_node.kind = NodeKind::File;
        base.write_batch(&StoreBatch {
            files: &[hidden_symbol_file, hidden_file_node_file, retained.clone()],
            nodes: &[symbol, file_node], ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let replacements = [file("hidden-symbol.ts", "new"), file("hidden-file-node.ts", "new")];
        layer.overlay.write_batch(&StoreBatch { files: &replacements, ..Default::default() }).unwrap();
        oracle.write_batch(&StoreBatch { files: &[retained, replacements[0].clone(), replacements[1].clone()], ..Default::default() }).unwrap();
        let counts = CountReads::parsed_file_counts(&layer).unwrap();
        assert_eq!(counts, [(Language::Typescript, 3, 1)]);
        assert_eq!(counts, CountReads::parsed_file_counts(&oracle).unwrap());
    }

    #[test]
    fn zit_parsed_file_counts_merge_visible_files_and_symbols() {
        let (dir, base) = writer("parsed-counts-merged");
        let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
        let mut js_parsed = file("base-parsed.js", "base");
        js_parsed.language = Language::Javascript;
        js_parsed.node_count = 3;
        let mut js_empty = file("base-empty.js", "base");
        js_empty.language = Language::Javascript;
        let ts_symbol = file("base-symbol.ts", "base");
        let ts_empty = file("base-empty.ts", "base");
        let mut hidden = file("shadow.ts", "old");
        hidden.node_count = 4;
        let mut deleted = file("gone.txt", "old");
        deleted.language = Language::Unknown;
        deleted.node_count = 3;
        let base_files = [js_parsed.clone(), js_empty.clone(), ts_symbol.clone(), ts_empty.clone(), hidden, deleted];
        let symbol = node("base-symbol", "symbol", "base-symbol.ts", 1);
        base.write_batch(&StoreBatch { files: &base_files, nodes: &[symbol.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let mut js_symbol = file("overlay-symbol.js", "new");
        js_symbol.language = Language::Javascript;
        js_symbol.node_count = 0;
        let mut js_unparsed = file("overlay-empty.js", "new");
        js_unparsed.language = Language::Javascript;
        let mut ts_parsed = file("overlay-parsed.ts", "new");
        ts_parsed.node_count = 2;
        let overlay_files = [file("shadow.ts", "new"), js_symbol, js_unparsed, ts_parsed, file("overlay-empty.ts", "new")];
        let mut overlay_symbol = node("overlay-symbol", "symbol", "overlay-symbol.js", 1);
        overlay_symbol.language = Language::Javascript;
        let mut file_node = node("file-node", "file", "overlay-empty.ts", 1);
        file_node.kind = NodeKind::File;
        let overlay_nodes = [overlay_symbol, file_node];
        layer.overlay.write_batch(&StoreBatch { files: &overlay_files, nodes: &overlay_nodes, ..Default::default() }).unwrap();
        layer.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("gone.txt".into()))])).map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        let merged_files = [js_parsed, js_empty, ts_symbol, ts_empty, overlay_files[0].clone(), overlay_files[1].clone(), overlay_files[2].clone(), overlay_files[3].clone(), overlay_files[4].clone()];
        oracle.write_batch(&StoreBatch { files: &merged_files, nodes: &[symbol, overlay_nodes[0].clone(), overlay_nodes[1].clone()], ..Default::default() }).unwrap();
        let counts = CountReads::parsed_file_counts(&layer).unwrap();
        assert_eq!(counts, [(Language::Javascript, 4, 2), (Language::Typescript, 5, 2)]);
        assert_eq!(counts, CountReads::parsed_file_counts(&oracle).unwrap());
    }

    #[test]
    fn zit_a_stat_record_is_parsed_by_its_node_count_or_the_base_symbols_it_keeps() {
        for (label, base_symbol, record_node_count, parsed) in
            [("symbol", true, 1, 1), ("bare", false, 1, 0), ("counted", false, 3, 1), ("both", true, 3, 1)]
        {
            let (dir, base) = writer(&format!("parsed-counts-stat-{label}"));
            let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
            let symbols = if base_symbol { vec![node("kept-symbol", "symbol", "kept.ts", 1)] } else { Vec::new() };
            let base_batch = StoreBatch { files: &[file("kept.ts", "same")], nodes: &symbols, ..Default::default() };
            base.write_batch(&base_batch).unwrap();
            oracle.write_batch(&base_batch).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let mut stat = file("kept.ts", "same");
            stat.node_count = record_node_count;
            layer.overlay.write_batch(&StoreBatch { files: &[stat.clone()], ..Default::default() }).unwrap();
            oracle.write_batch(&StoreBatch { files: &[stat], ..Default::default() }).unwrap();
            let counts = CountReads::parsed_file_counts(&layer).unwrap();
            assert_eq!(counts, [(Language::Typescript, 1, parsed)], "{label}");
            assert_eq!(counts, CountReads::parsed_file_counts(&oracle).unwrap(), "{label}");
        }
    }
}
