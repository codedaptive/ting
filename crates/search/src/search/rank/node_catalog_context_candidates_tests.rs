// codechi:test zit
use super::rank_fixture::{catalog, node};

#[test]
fn rare_co_names_boost_shared_files_before_per_name_trimming() {
    let mut nodes = vec![node("rare", "RareService", "src/a.rs")];
    for i in 0..60 {
        nodes.push(node(&format!("n{i}"), "run", &format!("src/z{i}.rs")));
    }
    nodes.push(node("wanted", "run", "src/a.rs"));
    let catalog = catalog(&nodes);
    let hits = catalog.context_candidates(&["RareService".into(), "RUN".into()], &[], 16);
    assert!(hits.iter().any(|h| h.id == "rare"));
    assert_eq!(hits[0].score, 21.0);
    // The SQL-compatible per-name fetch precedes co-location ranking: a row past that fetch is not invented.
    assert!(!hits.iter().any(|h| h.id == "wanted"));
}
