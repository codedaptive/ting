// codechi:test rit
//! Sibling tests of `cics_transid_index` (fork cics.ts:34-54): which data items map a transaction id to which program.

use super::cics_transid_index::cics_transid_index;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn module(id: &str, file: &str) -> Node {
    node(id, NodeKind::Module, id, id, file, Language::Cobol, 1)
}

fn data(id: &str, kind: NodeKind, name: &str, file: &str, line: u32, signature: &str) -> Node {
    let mut n = node(id, kind, name, name, file, Language::Cobol, line);
    n.signature = Some(signature.into());
    n
}

fn context(nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for n in nodes {
        ctx.add_file(&n.file_path.clone(), "");
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn cics_transid_index_maps_each_declared_id_to_its_program() {
    use NodeKind::{Constant, Field, Variable};
    // The variable in Z.cbl comes before the field in A.cbl: kinds order first, then paths.
    let ctx = context(vec![
        module("mod-a", "app/A.cbl"),
        module("mod-z", "app/Z.cbl"),
        data("a-cb01", Field, "WS-TRANID", "app/A.cbl", 5, "05 WS-TRANID PIC X(04) VALUE 'CB01'."),
        data("cpy-cpvs", Field, "WS-CICS-TRANID", "app/COPY.cpy", 2, "05 WS-CICS-TRANID PIC X(04) VALUE 'CPVS'"),
        data("z-dup", Variable, "WS-TRAN-ID", "app/Z.cbl", 9, "01 WS-TRAN-ID PIC X(04) VALUE 'DUP1'."),
        data("a-dup", Field, "WS-TRAN", "app/A.cbl", 3, "05 WS-TRAN PIC X(04) VALUE 'DUP1'."),
        data("a-pgm", Field, "WS-PGMNAME", "app/A.cbl", 4, "05 WS-PGMNAME PIC X(04) VALUE 'PGM1'."),
        data("a-lower", Constant, "my-tranid", "app/A.cbl", 6, "88 my-tranid value \"cb0x\"."),
        data("a-five", Field, "WS-TRANID5", "app/A.cbl", 7, "05 WS-TRANID5 PIC X(05) VALUE 'ABCDE'."),
        data("z-cpvs", Field, "WS-TRANID", "app/Z.cbl", 3, "05 WS-TRANID PIC X(04) VALUE 'CPVS'."),
    ]);
    let index = cics_transid_index(&ctx);
    let rows: [(&str, &str, Option<&str>); 7] = [
        ("a program's field", "CB01", Some("mod-a")),
        ("a copybook declaration does not block a later program's", "CPVS", Some("mod-z")),
        ("first wins: the variable before the field", "DUP1", Some("mod-z")),
        ("a name without TRAN is ignored", "PGM1", None),
        ("a lowercase value is uppercased", "CB0X", Some("mod-a")),
        ("a five-character value is ignored", "ABCDE", None),
        ("nor is its four-character prefix taken", "ABCD", None),
    ];
    let mut failures = Vec::new();
    for (case, tx, expected) in rows {
        let actual = index.get(tx).map(String::as_str);
        if actual == expected {
            eprintln!("PASS {case}");
        } else {
            failures.push(format!("{case}: {tx} expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "rows failed:\n{}", failures.join("\n"));
    assert_eq!(index.len(), 4, "only CB01, CPVS, DUP1 and CB0X map: {index:?}");
}
