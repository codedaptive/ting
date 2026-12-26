use std::fs;
use std::path::Path;

pub fn copy_lineage(root: &Path) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/scenarios/lineage");
    let target = root.join("crates/tessera/tests/parity/scenarios/lineage");
    fs::create_dir_all(&target).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), target.join(entry.file_name())).unwrap();
    }
}
