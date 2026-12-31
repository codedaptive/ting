// codechi:test zit
use super::write_cold_nodes;
use crate::database::test_store::{node, writer};
use ::shared::NodeKind;

#[test]
fn assigns_sorted_ids_after_last_wins_and_segments_kept_symbols_once() {
    let (_dir, store) = writer("cold-nodes");
    let mut import = node("c", "NoVocab", "a.ts", 9);
    import.kind = NodeKind::Import;
    let nodes = [
        node("b", "Old", "a.ts", 1),
        node("b", "GetUser", "a.ts", 2),
        node("a", "GetUser", "a.ts", 3),
        node("", "Empty", "a.ts", 4),
        node("d", "Lost", "a.ts", 5),
        node("d", "", "a.ts", 6),
        node("e", "Missing", "", 7),
        import,
    ];
    assert_eq!(store.merge_cold_shard(|shard| write_cold_nodes(shard, &nodes, 8)).unwrap(), (3, 5));
    let db = rusqlite::Connection::open(store.path()).unwrap();
    for (sql, expected) in [
        ("SELECT group_concat(id || ':' || row_id || ':' || name_lower) FROM (SELECT * FROM nodes ORDER BY row_id)", "a:8:getuser,b:9:getuser,c:10:novocab"),
        ("SELECT group_concat(segment || ':' || name) FROM (SELECT * FROM name_segment_vocab ORDER BY segment)", "get:GetUser,user:GetUser"),
    ] {
        assert_eq!(db.query_row(sql, [], |row| row.get::<_, String>(0)).unwrap(), expected);
    }
}
