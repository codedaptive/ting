// codechi:test zit
//! The checked-in known-differences list on rows 3, 27, 28, 29, 30, 31, 32 and 33: each excuses only its own answers.
use crate::missing::missing;
use crate::read_known_differences::read_known_differences;
use crate::split_known::split_known;

#[test]
fn zit_checked_in_known_row_3_excuses_only_queuekit_corpus_answers() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ))
    .unwrap();
    let known = read_known_differences(&text).unwrap();
    let flat = missing("files", "queuekit-flat");
    let grouped = missing("files", "queuekit-grouped");
    let status = missing("status", "text");
    let (failures, excused) = split_known(
        vec![flat.clone(), grouped.clone(), status.clone()],
        &known,
        "corpus",
    );
    let (swift_failures, swift_excused) = split_known(vec![flat.clone()], &known, "swift");
    assert_eq!(swift_failures, vec![flat.clone()]);
    assert!(swift_excused.is_empty());
    assert_eq!(failures, vec![status]);
    assert_eq!(excused.len(), 2);
    assert_eq!(excused[0].0, flat);
    assert!(excused[0].1.starts_with("#3 "));
    assert_eq!(excused[1].0, grouped);
    assert!(excused[1].1.starts_with("#3 "));
}

#[test]
fn zit_checked_in_known_rows_27_and_28_excuse_only_the_blast_base_json_answers() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ))
    .unwrap();
    let known = read_known_differences(&text).unwrap();
    let blast = missing("blast", "base-json");
    let node = missing("node", "type");
    let js_other = vec![
        node.clone(),
        missing("node", "type.checkpoint"),
        missing("node", "type.fresh"),
        missing("impact", "type-depth1"),
        missing("impact", "func-depth1"),
        missing("impact", "func-depth1.checkpoint"),
        missing("impact", "func-depth1.fresh"),
    ];
    let cases = [
        ("javascript", js_other, Some("#27 ")),
        ("typescript", vec![node], Some("#28 ")),
        ("tsx", vec![], None),
        ("jsx", vec![], None),
        ("rust", vec![], None),
    ];
    let mut mismatches = Vec::new();
    for (language, other, prefix) in cases {
        let input = std::iter::once(blast.clone())
            .chain(other.clone())
            .collect();
        let (failures, excused) = split_known(input, &known, language);
        let expected_failures = if prefix.is_some() {
            other
        } else {
            vec![blast.clone()]
        };
        let excused_ok = match prefix {
            Some(prefix) => {
                excused.len() == 1 && excused[0].0 == blast && excused[0].1.starts_with(prefix)
            }
            None => excused.is_empty(),
        };
        if failures != expected_failures || !excused_ok {
            mismatches.push((language, failures, excused));
        }
    }
    assert_eq!(mismatches, vec![]);
}

#[test]
fn zit_checked_in_known_row_33_excuses_only_the_razor_status_text() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ))
    .unwrap();
    let known = read_known_differences(&text).unwrap();
    let status = missing("status", "text");
    let blast = missing("blast", "base");
    let callers = missing("callers", "func");
    let cases = [
        (
            "razor",
            vec![status.clone(), blast.clone(), callers.clone()],
            vec![blast, callers],
            vec![(status.clone(), "#33 ")],
        ),
        ("csharp", vec![status.clone()], vec![status], vec![]),
    ];
    let mut mismatches = Vec::new();
    for (language, input, expected_failures, expected_excused) in cases {
        let (failures, excused) = split_known(input, &known, language);
        let excused_ok = excused.len() == expected_excused.len()
            && excused.iter().zip(&expected_excused).all(
                |((actual, reason), (expected, prefix))| {
                    actual == expected && reason.starts_with(prefix)
                },
            );
        if failures != expected_failures || !excused_ok {
            mismatches.push((language, failures, excused));
        }
    }
    assert_eq!(mismatches, vec![]);
}

#[test]
fn zit_checked_in_known_rows_29_to_32_excuse_only_the_php_include_answers() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ))
    .unwrap();
    let known = read_known_differences(&text).unwrap();
    let status = missing("status", "text");
    let flat = missing("files", "dir-flat");
    let tree = missing("files", "dir-tree");
    let blast = missing("blast", "base");
    let callers = missing("callers", "func");
    let cases = [
        (
            "yaml",
            vec![
                status.clone(),
                flat.clone(),
                tree.clone(),
                blast.clone(),
                callers.clone(),
            ],
            vec![blast.clone(), callers],
            vec![
                (status.clone(), "#29 "),
                (flat.clone(), "#31 "),
                (tree.clone(), "#32 "),
            ],
        ),
        (
            "twig",
            vec![status.clone(), flat.clone(), tree.clone(), blast.clone()],
            vec![flat, tree, blast],
            vec![(status.clone(), "#30 ")],
        ),
        ("php", vec![status.clone()], vec![status], vec![]),
    ];
    let mut mismatches = Vec::new();
    for (language, input, expected_failures, expected_excused) in cases {
        let (failures, excused) = split_known(input, &known, language);
        let excused_ok = excused.len() == expected_excused.len()
            && excused.iter().zip(&expected_excused).all(
                |((actual, reason), (expected, prefix))| {
                    actual == expected && reason.starts_with(prefix)
                },
            );
        if failures != expected_failures || !excused_ok {
            mismatches.push((language, failures, excused));
        }
    }
    assert_eq!(mismatches, vec![]);
}
