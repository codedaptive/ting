//! Check CLI goldens: one answer per query row, no duplicate rows, index/build.txt and one answer per scenario,
//! with nothing unmatched. `bin/run-harness.sh` writes them; see the parity README's "The golden set".

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn row_answers(contents: &str) -> Vec<String> {
    contents
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut columns = line.split('\t');
            format!("{}/{}.txt", columns.next().unwrap(), columns.next().unwrap())
        })
        .collect()
}

fn collect_answers(root: &Path, dir: &Path, answers: &mut BTreeSet<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_answers(root, &path, answers);
        } else if path.is_file() && path.extension().is_some_and(|ext| ext == "txt") {
            answers.insert(
                path.strip_prefix(root)
                    .unwrap()
                    .iter()
                    .map(|part| part.to_str().unwrap())
                    .collect::<Vec<_>>()
                    .join("/"),
            );
        }
    }
}

fn zut_done1_has_64_rows_including_index_build() {
    let parity = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let queries = fs::read_to_string(parity.join("queries.tsv")).unwrap();
    assert_eq!(row_answers(&queries).len() + 1, 64);
}

fn zut_done1_appends_the_five_cli_rows_with_exact_arguments() {
    let parity = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let queries = fs::read_to_string(parity.join("queries.tsv")).unwrap();
    let rows: Vec<_> = queries.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect();
    assert!(rows.ends_with(&[
        "checkpoint\tplain\t.",
        "checkpoint\tfresh\t--fresh\t.",
        "checkpoint\tjson\t-j\t.",
        "cli-explore\tcodex-memory-file\tapps/mootx01/Sources/MootInstallerCore/CodexMemory.swift\t--max-files\t1",
        "context\toutbox-insert\thow does the outbox store insert entries",
        "affected\toutbox-store-depth1\tpackages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift\t-d\t1",
        "implementations\tembedding-provider\tEmbeddingProvider",
        "cycles\trepo",
    ]), "unexpected final rows: {rows:?}");
}

fn golden_fork_has_exactly_one_answer_per_query_row() {
    let parity = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let fork = parity.join("golden/fork");
    let mut expected = BTreeSet::new();
    let duplicate: Vec<_> = row_answers(&fs::read_to_string(parity.join("queries.tsv")).unwrap())
        .into_iter()
        .filter(|answer| !expected.insert(answer.clone()))
        .collect();
    expected.insert("index/build.txt".to_string());
    for entry in fs::read_dir(parity.join("scenarios")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() && path.extension().is_some_and(|ext| ext == "sh") {
            expected.insert(format!("scenarios/{}.txt", path.file_stem().unwrap().to_str().unwrap()));
        }
    }
    let mut actual = BTreeSet::new();
    collect_answers(&fork, &fork, &mut actual);
    let missing: Vec<_> = expected.difference(&actual).cloned().collect();
    let extra: Vec<_> = actual.difference(&expected).cloned().collect();
    assert!(
        missing.is_empty() && extra.is_empty() && duplicate.is_empty(),
        "missing: {missing:?}\nextra: {extra:?}\nduplicate: {duplicate:?}"
    );
}

case_table! {
    zut_done1_has_64_rows_including_index_build,
    zut_done1_appends_the_five_cli_rows_with_exact_arguments,
    golden_fork_has_exactly_one_answer_per_query_row,
}
