// codechi:test zut
use super::sync_reply::sync_reply;
use super::SyncAnswer;
use ::index::{new_index_result, SyncResult};

fn synced(added: &[&str], modified: &[&str], removed: &[&str]) -> SyncResult {
    let strings = |items: &[&str]| items.iter().map(|item| (*item).to_string()).collect::<Vec<_>>();
    SyncResult {
        success: true,
        cancelled: false,
        files_checked: 5,
        added: strings(added),
        modified: strings(modified),
        removed: strings(removed),
        unchanged: 1,
        failed: Vec::new(),
        not_read: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(0, 0.25),
        warnings: Vec::new(),
    }
}

#[test]
fn a_held_roots_sync_answers_its_count_and_its_whole_result() {
    let rows = [
        ("changed", synced(&["src/b.rs"], &["src/a.rs", "src/c.rs"], &["src/d.rs"]), 4, vec!["src/b.rs"]),
        ("nothing changed", synced(&[], &[], &[]), 0, vec![]),
    ];
    for (name, result, changed, added) in rows {
        let reply = sync_reply(&result);
        assert_eq!(reply["filesChanged"], changed, "{name}");
        let sync: SyncAnswer = serde_json::from_value(reply["sync"].clone()).expect(name);
        assert_eq!((sync.success, sync.added), (true, added.into_iter().map(String::from).collect::<Vec<_>>()), "{name}");
    }
}
