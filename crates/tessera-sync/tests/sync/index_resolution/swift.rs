use super::*;

/// `files` Swift files. File `i` declares a protocol `Proto<i>`, a `Base<i>` conforming to a protocol, with an
/// instance method and a static factory, a `Child<i>` that extends a base and conforms to two protocols, each
/// declared elsewhere in the tree, and a free
/// function `helper<i>`. `Child<i>.run<i>` calls an inherited method (a supertype read), a method on a typed
/// receiver, a `Type.member` that resolves, a `Type.member` that does not (a `references` edge from the failure), a
/// free function and a name nothing declares, each declared in another file, so related references fall into
/// different batches of 100.
pub(super) fn swift_hierarchy(root: &Path, files: usize) {
    for i in 0..files {
        let (j, k, m) = ((i + files / 2) % files, (i + 7) % files, (i + 13) % files);
        let source = format!(
            "import Foundation\n\n\
             protocol Proto{i} {{\n    func act{i}()\n}}\n\n\
             class Base{i}: Proto{m} {{\n    func act{m}() {{}}\n    func base{i}() {{}}\n    \
             static func make{i}() -> Base{i} {{ Base{i}() }}\n}}\n\n\
             class Child{i}: Base{j}, Proto{k}, Proto{j} {{\n    func act{k}() {{}}\n\n    \
             func run{i}(other: Base{m}) {{\n        base{j}()\n        other.base{m}()\n        \
             _ = Base{m}.make{m}()\n        Base{k}.missing{i}()\n        helper{m}()\n        vanish{i}()\n    }}\n}}\n\n\
             func helper{i}() {{}}\n"
        );
        write(root, &format!("Sources/App/Mod{i:03}.swift"), &source);
    }
}

/// Every reference row left (pending or parked), all kinds, every field but the row id, as sorted lines.
pub(super) fn references_left(store: &Store) -> Vec<String> {
    let mut kinds: Vec<ReferenceKind> = EdgeKind::ALL.iter().map(|k| ReferenceKind::Edge(*k)).collect();
    kinds.push(ReferenceKind::FunctionRef);
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        for node in store.nodes_by_file(&file.path).unwrap() {
            for r in store.references_from(&node.id, &kinds).unwrap() {
                rows.push(format!("{:?}", UnresolvedReference { row_id: None, ..r }));
            }
        }
    }
    rows.sort();
    rows
}

/// Cold-builds `root` into `db` with `resolve_batch`: the store, references stored and tried, and `Resolving` reports.
pub(super) fn build_swift(root: &Path, db: &Path, resolve_batch: usize) -> (Store, usize, usize, Vec<usize>) {
    let store = Store::open_writer(db).unwrap();
    let mut resolving = Vec::new();
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Resolving {
            resolving.push(p.current);
        }
    };
    let options = IndexOptions { indexed_at: Some(1_000), threads: 2, resolve_batch, ..IndexOptions::default() };
    let result = index_repo(root, &store, &options, &mut NoSearchSink, &mut progress, None).unwrap();
    assert!(result.success, "{result:?}");
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("{:?}", result.resolution)
    };
    (store, result.references_stored, run.stats.total, resolving)
}
