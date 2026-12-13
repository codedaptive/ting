//! Copies the harness the scripts run from (bin/, the named scenarios and the data files) into the sandbox, so a run
//! reads the scripts as they are in this checkout. The tool adapter is not copied: install_fake_tool writes its stand-in.
use std::fs;
use std::path::Path;

const DATA: [&str; 6] = [
    "harness.conf",
    "queries.tsv",
    "samples.tsv",
    "lang-symbols.tsv",
    "lang-queries.tsv",
    "known-differences.tsv",
];

pub fn copy_harness(root: &Path, scenarios: &[&str]) {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let dst = root.join("crates/tessera-parity/tests/parity");
    fs::create_dir_all(dst.join("bin")).unwrap();
    fs::create_dir_all(dst.join("scenarios")).unwrap();
    for entry in fs::read_dir(src.join("bin")).unwrap() {
        let path = entry.unwrap().path();
        fs::copy(&path, dst.join("bin").join(path.file_name().unwrap())).unwrap();
    }
    for name in scenarios {
        let file = format!("{name}.sh");
        fs::copy(
            src.join("scenarios").join(&file),
            dst.join("scenarios").join(&file),
        )
        .unwrap();
    }
    for file in DATA {
        fs::copy(src.join(file), dst.join(file)).unwrap();
    }
}
