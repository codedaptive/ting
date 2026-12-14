use super::*;

pub(super) fn outside(server: &Server, root: &Path, command: &str, partial: bool) {
    let result = match command {
        "files" => query(server, root, command, &["--filter", "outside"]),
        "node" => query(server, root, command, &["-f", "outside/b.rs"]),
        _ => query(server, root, command, &["alpha", "--in", "outside"]),
    };
    match (command, partial) {
        ("node", true) => {
            assert_eq!(result.code, 0, "{result:?}");
            assert_eq!(
                masked(&result.out),
                signed(&format!("{}\n\nIndex: [state]\n", outside_folder_text("outside/b.rs")))
            );
            assert_eq!(result.err, "");
        }
        ("node", false) => {
            assert_eq!(result.code, 0, "{result:?}");
            assert!(
                result
                    .out
                    .contains("No indexed file matches \"outside/b.rs\"."),
                "{result:?}"
            );
            assert!(!result.out.contains(PARTIAL_INDEX_SIGN));
            assert_eq!(result.err, "");
        }
        ("files", true) => {
            assert_eq!(result.code, 0);
            assert_eq!(
                masked(&result.out),
                signed(&format!(
                    "{} {}\n\nIndex: [state]\n",
                    UNICODE_GLYPHS.info,
                    outside_folder_text("outside")
                ))
            );
            assert_eq!(result.err, "");
        }
        ("files", false) => {
            assert_eq!(result.code, 0);
            assert!(
                result.out.contains("No files found matching the criteria."),
                "{result:?}"
            );
            assert!(!result.out.contains(PARTIAL_INDEX_SIGN));
        }
        ("grep", true) => {
            assert_eq!(result.code, 1);
            assert_eq!(result.out, "");
            assert_eq!(
                result.err,
                format!("✗ {}\n", outside_folder_text("outside"))
            );
        }
        _ => {
            assert_eq!(result.code, 1);
            assert_eq!(result.out, "");
            assert!(result.err.contains("outside"), "{result:?}");
            assert!(!result.err.contains(PARTIAL_INDEX_SIGN));
            assert!(!result.err.contains(&outside_folder_text("outside")));
        }
    }
}

pub(super) fn graph_outside(command: &str, symbol: &str, fixture: TestProject, formats: &[bool]) {
    let _slot = crate::process_slot::process_slot(false);
    let root = fixture.root();
    let read = || {
        let server = primed(root);
        formats.iter().map(|&json| {
            let mut args = vec![symbol, "--file", "outside/b.rs"];
            if json {
                args.push("--json");
            }
            query(&server, root, command, &args)
        }).collect::<Vec<_>>()
    };
    let full = read();
    git(root, &["sparse-checkout", "set", "inside"]);
    settle_index(root);
    for ((full, sparse), &json) in full.into_iter().zip(read()).zip(formats) {
        check_graph(command, symbol, json, full, sparse);
    }
}

fn check_graph(command: &str, symbol: &str, json: bool, full: Answer, sparse: Answer) {
    assert_eq!(full.code, 0, "{full:?}");
    assert!(!full.out.contains(PARTIAL_INDEX_SIGN));
    assert!(!full.err.contains(PARTIAL_INDEX_SIGN));
    let old = format!("no definition of \"{symbol}\" matches file \"outside/b.rs\" — showing all definitions instead.");
    let note = format!(
        "{} Showing all definitions of \"{symbol}\" instead.",
        outside_folder_text("outside/b.rs")
    );
    if json {
        let value: serde_json::Value = serde_json::from_str(&full.out).unwrap();
        assert_eq!(value["note"], old);
    } else {
        assert_eq!(full.out.lines().next().unwrap(), format!("{} {old}", UNICODE_GLYPHS.warn));
    }
    assert_eq!(sparse.code, 0, "{sparse:?}");
    if json {
        let value: serde_json::Value = serde_json::from_str(&sparse.out).unwrap();
        assert_eq!(value["note"], note);
        assert_eq!(sparse.err, format!("{}{PARTIAL_INDEX_SIGN}\n", full.err));
    } else {
        let expected = full.out.replacen(&old, &note, 1);
        let expected = if counts_unheld(command) { with_not_indexed_line(&expected) } else { expected };
        assert_eq!(masked(&sparse.out), masked(&signed(&expected)));
        assert_eq!(sparse.err, full.err);
    }
    assert!(!sparse.out.contains(&old));
    assert!(!sparse.err.contains(&old));
}
