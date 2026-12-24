use std::fs;
use std::path::Path;

const DATA: [&str; 8] = [
    "cli_only.tsv",
    "jin.toml",
    "harness.conf",
    "queries.tsv",
    "samples.tsv",
    "lang-symbols.tsv",
    "lang-queries.tsv",
    "known-differences.tsv",
];

const UPSTREAM: [&str; 2] = ["package.json", "package-lock.json"];

pub fn copy_harness(root: &Path, scenarios: &[&str]) {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let dst = root.join("crates/tessera/tests/parity");
    fs::create_dir_all(dst.join("bin")).unwrap();
    fs::create_dir_all(dst.join("scenarios")).unwrap();
    fs::create_dir_all(dst.join("upstream")).unwrap();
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
    for file in UPSTREAM {
        fs::copy(src.join("upstream").join(file), dst.join("upstream").join(file)).unwrap();
    }
}
