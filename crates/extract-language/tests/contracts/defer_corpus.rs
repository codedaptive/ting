//! Corpus: mootx01-ce at 4e076e80, the 104 files the kernel defers.
//! Answers: packaged codegraph 1.6.2-sm.12 at 4fdda779, made by the tracked
//! recipe `defer_recipe/README.md` with `defer_recipe/fork-extract.js`.
use serde_json::Value;
use extract_language::extract_language_source;
use ::extract_base::KernelError;
use ::shared_model::Language;

fn required_dir(name: &str) -> std::path::PathBuf {
    std::env::var_os(name).map(std::path::PathBuf::from).unwrap_or_else(|| {
        panic!("{name} is unset; see crates/extract-golden/tests/extract/defer_recipe/README.md")
    })
}

/// Extend the checked-in fork comparison when the caller supplies external data.
/// Supplying just one directory is an error.
pub fn compare_if_configured() {
    if std::env::var_os("DEFER_CORPUS_CLONE").is_none() && std::env::var_os("DEFER_CORPUS_ANSWERS").is_none() {
        return;
    }
    let corpus = required_dir("DEFER_CORPUS_CLONE");
    let answers = required_dir("DEFER_CORPUS_ANSWERS");
    let list = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../extract-golden/tests/extract/defer_recipe/defer-list.txt")).unwrap();
    let mut totals = (0, 0, 0, 0, 0, 0);
    let mut failures = Vec::new();
    for path in list.lines().filter(|line| !line.is_empty()) {
        totals.0 += 1;
        let language = match path.rsplit('.').next().unwrap() {
            "swift" => Language::Swift, "rs" => Language::Rust, "h" => Language::C,
            "metal" => Language::Cpp, other => panic!("unknown extension: {other}"),
        };
        let source = std::fs::read_to_string(corpus.join(path)).unwrap();
        let golden: Value = serde_json::from_str(&std::fs::read_to_string(answers.join(format!("{}.json", path.replace('/', "__")))).unwrap()).unwrap();
        match std::panic::catch_unwind(|| extract_language_source(path, &source, language)) {
            Ok(Ok(result)) => {
                totals.1 += 1;
                totals.2 += result.nodes.len(); totals.3 += result.edges.len(); totals.4 += result.unresolved_references.len();
                let actual = extract_golden::ordered(&result);
                if actual == golden { totals.5 += 1; println!("{path}: ok match"); continue; }
                println!("{path}: ok mismatch");
                for key in ["nodes", "edges", "unresolvedReferences", "errors"] {
                    let a = actual[key].as_array().unwrap(); let b = golden[key].as_array().unwrap();
                    for i in (0..a.len().max(b.len())).filter(|&i| a.get(i) != b.get(i)).take(5) {
                        println!("  {key}[{i}]: actual {:?}; fork {:?}", a.get(i), b.get(i));
                    }
                }
            }
            Ok(Err(err)) => {
                let status = if matches!(err, KernelError::Defer(_)) { "defer" } else { "err" };
                println!("{path}: {status} mismatch: {err}");
                failures.push(path);
            }
            Err(_) => {
                println!("{path}: panic mismatch");
                failures.push(path);
            }
        }
    }
    println!("files={} ok={} nodes={} edges={} refs={} exact={}", totals.0, totals.1, totals.2, totals.3, totals.4, totals.5);
    assert_eq!(totals.0, 104, "corpus file count");
    assert!(failures.is_empty(), "extraction failures: {failures:?}");
}
