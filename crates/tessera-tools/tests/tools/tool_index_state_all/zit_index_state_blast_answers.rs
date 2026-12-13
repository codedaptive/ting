use super::*;

const LIB: &str = "pub mod caller;\npub fn target() { let marker = 7; }\n";

fn blast_repo() -> BlastRepo {
    let repo = BlastRepo::new("index-state");
    repo.write("src/lib.rs", &LIB.replace("= 7", "= 6"));
    repo.write("src/caller.rs", "pub fn caller() { crate::target(); }\n");
    repo.commit("initial");
    repo.write("src/lib.rs", LIB);
    repo.index();
    repo
}

fn check((format, stale_file): (&str, bool)) {
    let repo = blast_repo();
    if stale_file {
        stale_at(&repo.root, "src/lib.rs", LIB);
    }
    let text = repo.blast_text(json!({"format":format}), &[]);
    if format == "json" {
        let value: Value = serde_json::from_str(&text).unwrap();
        assert!(text.ends_with("}\n"), "{text}");
        assert_eq!(value["indexState"], json!([{"folder":repo.root, "revision":null, "writes":1}]));
        assert!(text.rfind("\"indexState\"").unwrap() > text.rfind("\"areas\"").unwrap(), "{text}");
        if stale_file {
            assert_eq!(value["staleFiles"], json!(["src/lib.rs"]));
            assert!(text.rfind("\"staleFiles\"").unwrap() > text.rfind("\"indexState\"").unwrap(), "{text}");
        } else {
            assert!(value.get("staleFiles").is_none(), "{text}");
        }
    } else if stale_file {
        assert!(text.ends_with("\n\nStale: src/lib.rs\nIndex: no revision write 1"), "{text}");
    } else {
        assert!(text.ends_with("\n\nIndex: no revision write 1"), "{text}");
    }
}

fn refusal((args, evidence): (Value, &str)) {
    let repo = blast_repo();
    let text = repo.blast_text(args, &[]);
    assert!(text.contains(evidence), "{text}");
    assert!(!text.contains("Index:"), "{text}");
    assert!(!text.contains("\"indexState\""), "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check;
        text: (("text", false)),
        markdown: (("markdown", false)),
        json: (("json", false)),
        stale_text: (("text", true)),
        stale_json: (("json", true)),
    );
    rows!(cases, refusal;
        unknown_base: ((json!({"base":"no-such-branch"}), "no-such-branch")),
        bad_format: ((json!({"format":"yaml"}), "format")),
    );
}
