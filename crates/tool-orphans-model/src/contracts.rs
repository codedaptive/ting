//! Checks shared by the graph and file adapters and their in-memory counterparts.
use crate::{OrphansIo, OrphansStore};

/// Extra declarations in deliberately unsorted order, including every non-seed kind.
pub const OVERLAPS: [(&str, &str, u32, u32); 8] = [
    ("short", "constant", 10, 16), ("late", "function", 12, 18), ("outer", "struct", 2, 20),
    ("file", "file", 1, 20), ("import", "import", 10, 20), ("export", "export", 10, 20),
    ("parameter", "parameter", 10, 20), ("route", "route", 10, 20),
];

/// Check the same method, parent, conformance, call and parked references in both stores.
pub fn store(reads: &dyn OrphansStore) {
    assert_eq!(reads.indexed_hash("a.rs").unwrap().as_deref(), Some("abc"));
    assert_eq!(reads.indexed_hash("missing.rs").unwrap(), None);
    let method = &["m".to_owned()];
    let owner = &["t".to_owned()];
    let names = &["Widget".to_owned()];
    let found = reads.symbols_overlapping("a.rs", 20, 21).unwrap();
    let ids = |nodes: &[crate::OrphanNode]| nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&found), ["outer", "m", "t"]);
    assert_eq!((&*found[1].name, found[1].start_line, found[1].end_line), ("run", 10, 20));
    let all = reads.symbols_overlapping("a.rs", 12, 12).unwrap();
    assert_eq!(ids(&all), ["outer", "m", "t", "short", "late"]);
    assert!(all.iter().all(|n| n.language.is_empty() && n.start_column == 0 && n.end_column == u32::MAX));
    for (id, kind, _, _) in OVERLAPS {
        assert_eq!(reads.nodes_by_ids(&[id.into()]).unwrap()[0].kind, kind);
    }
    assert!(reads.symbols_overlapping("a.rs", 21, 22).unwrap().is_empty());
    assert!(reads.symbols_overlapping("absent.rs", 10, 20).unwrap().is_empty());
    let nodes = reads.nodes_by_ids(&["m".into(), "missing".into()]).unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].id, "m");
    assert_eq!(reads.details(method).unwrap()["m"].language, "rust");
    assert!(reads.details(&[]).unwrap().is_empty());
    let uses = reads.incoming_uses(method).unwrap();
    assert_eq!(uses.len(), 1);
    assert_eq!((&*uses[0].source, &*uses[0].target, &*uses[0].kind), ("caller", "m", "calls"));
    assert!(reads.incoming_uses(owner).unwrap().is_empty());
    assert_eq!(reads.parents(method).unwrap()["m"], ["t"]);
    assert!(reads.parents(owner).unwrap().is_empty());
    assert_eq!(reads.types_named(names, &["class"]).unwrap()[0].id, "t");
    assert!(reads.types_named(names, &["method"]).unwrap().is_empty());
    assert_eq!(reads.conformances(owner).unwrap()["t"], ["base"]);
    assert!(reads.conformances(method).unwrap().is_empty());
    assert_eq!(reads.member_names(owner).unwrap()["t"], ["run".to_owned()].into());
    assert!(reads.member_names(method).unwrap().is_empty());
    assert_eq!(reads.external_conformances(owner).unwrap()["t"], ["pkg::Other"]);
    assert!(reads.external_conformances(method).unwrap().is_empty());
    let refs = reads.failed_refs_named(&["Other".into(), "Other".into(), "missing".into()]).unwrap();
    assert_eq!(refs.len(), 1);
    assert_eq!((&*refs[0].name_tail, &*refs[0].reference_name), ("Other", "pkg::Other"));
    assert!(reads.failed_refs_named(&[]).unwrap().is_empty());
}

/// Check one working file, a rename and two searchable lines with a one-hit cap.
pub fn io(io: &dyn OrphansIo, has_base: bool) {
    assert_eq!(io.pre_image("old.rs").as_deref(), has_base.then_some("before"));
    assert_eq!(io.source("a.rs").as_deref(), Some("run\nrun\n"));
    assert_eq!(io.source("missing.rs"), None);
    let result = io.search("^run$", 1).unwrap();
    assert_eq!(result.hits.len(), 1);
    assert_eq!((&*result.hits[0].path, result.hits[0].line, &*result.hits[0].text), ("a.rs", 1, "run"));
    assert!(result.truncated);
    let full = io.search("run", 2).unwrap();
    assert_eq!(full.hits.len(), 2);
    assert!(!full.truncated);
    assert!(io.search("never", 2).unwrap().hits.is_empty());
    assert!(io.search("(", 1).is_err());
}
