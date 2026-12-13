use super::*;
use std::time::Instant;

/// 20,000 nodes in 200 files, with docstrings on a third: rebuild, first query (loads the base), a 100-node file
/// replaced, and a query after it.
#[test]
fn measure_rebuild_and_replace_at_twenty_thousand_nodes() {
    let nodes: Vec<Node> = (0..20_000)
        .map(|i| {
            let mut n = func(
                &format!("function:{i:032x}"),
                &format!("handle{}Event{}", i % 97, i),
                &format!("src/m{}/f{}.rs", i % 13, i / 100),
            );
            if i % 3 == 0 {
                n.docstring = Some(format!(
                    "Handles event {i} for the module and returns its result"
                ));
            }
            n
        })
        .collect();
    let dir = TempDir::new("sidecar-measure");
    let db = dir.join(::store::location::DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&db).unwrap();
    let time = |what: &str, started: Instant| {
        println!("{what}: {:.1} ms", started.elapsed().as_secs_f64() * 1e3)
    };
    let started = Instant::now();
    writer.rebuild(&nodes).unwrap();
    time("rebuild 20000", started);
    let started = Instant::now();
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    time("reader open (loads base)", started);
    let started = Instant::now();
    assert_eq!(ids(&mut reader, "handles").len(), 6_667);
    time("query `handles` (6667 hits)", started);
    let file: Vec<Node> = nodes[..100]
        .iter()
        .map(|n| Node {
            name: format!("{}X", n.name),
            ..n.clone()
        })
        .collect();
    let started = Instant::now();
    writer.begin().unwrap();
    writer.replace_file("src/m0/f0.rs", &file).unwrap();
    writer.commit().unwrap();
    time("replace_file 100 nodes (begin..commit)", started);
    let started = Instant::now();
    assert_eq!(ids(&mut reader, "handles").len(), 6_667);
    time("query after the sync (reloads delta)", started);
}
