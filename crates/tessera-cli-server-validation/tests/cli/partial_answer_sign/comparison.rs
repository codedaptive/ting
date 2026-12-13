use super::*;
use crate::cases::attempt;

pub(super) type Row = (&'static str, &'static str, &'static [&'static str], &'static str);

/// Stop the full server before changing the checkout. A new server holds
/// the settled sparse index, so no answer races a watcher or a catch-up.
pub(super) fn compare(make: fn() -> TestProject, rows: &[Row]) {
    let _slot = crate::process_slot::process_slot(false);
    let labels = || rows.iter().map(|row| row.0).collect::<Vec<_>>().join(", ");
    let fixture = attempt(make).unwrap_or_else(|e| panic!("{}: {e}", labels()));
    let root = fixture.root();
    let read = || {
        let server = primed(root);
        rows.iter().map(|&(_, command, args, _)| {
            attempt(|| query(&server, root, command, args))
        }).collect::<Vec<_>>()
    };
    let full = attempt(read).unwrap_or_else(|e| panic!("{} (full): {e}", labels()));
    let sparse = attempt(|| {
        git(root, &["sparse-checkout", "set", "inside"]);
        settle_index(root);
        read()
    }).unwrap_or_else(|e| panic!("{} (sparse): {e}", labels()));

    let answers: Vec<_> = rows.iter().zip(full).zip(sparse)
        .map(|((&(name, command, args, kind), a), b)| (name, (command, args, kind, a, b)))
        .collect();
    crate::cases::table(&answers, |_, (command, args, kind, a, b)| {
        check(command, args, kind, a.as_ref().unwrap(), b.as_ref().unwrap());
    });
}

fn check(command: &str, args: &[&str], kind: &str, full: &Answer, sparse: &Answer) {
    assert_eq!(full.code, 0, "{full:?}");
    assert!(
        !full.out.contains(PARTIAL_INDEX_SIGN) && !full.err.contains(PARTIAL_INDEX_SIGN),
        "{full:?}"
    );
    if kind == "json" {
        serde_json::from_str::<serde_json::Value>(&full.out).unwrap();
    } else if kind == "zero" {
        assert!(full.out.is_empty() && !full.err.is_empty(), "{full:?}");
    } else {
        assert!(!full.out.is_empty(), "{full:?}");
    }
    if command == "implementations" && args[0] == "missing" {
        let message = if kind == "info_json" {
            let value: serde_json::Value = serde_json::from_str(&full.out).unwrap();
            value["message"].as_str().unwrap().to_string()
        } else {
            full.out.clone()
        };
        assert!(message.contains("Symbol \"missing\" not found"), "{full:?}");
    }
    assert_eq!(sparse.code, 0, "{sparse:?}");
    match kind {
        "json" | "info_json" => {
            // An `info_json` answer is the not-found guidance object: `message` and the state members.
            let expected = if counts_unheld(command) { with_not_indexed_json(&full.out) } else { masked_json(&full.out) };
            assert_eq!(masked_json(&sparse.out), expected);
            assert_eq!(sparse.err, format!("{}{PARTIAL_INDEX_SIGN}\n", full.err));
        }
        "zero" => {
            assert_eq!(sparse.out, "");
            assert_eq!(masked(&sparse.err), masked(&signed(&full.err)));
        }
        _ => {
            assert_eq!(sparse.err, full.err);
            let expected = if counts_unheld(command) { with_not_indexed_line(&full.out) } else { full.out.clone() };
            assert_eq!(masked(&sparse.out), masked(&signed(&expected)));
        }
    }
}
