// codechi:test zit
use super::with_cli_tokens_saved::with_cli_tokens_saved;
use ::server_core::savings::SavingsSession;
use ::shared::test_support::TempDir;
use std::path::Path;
use std::sync::Mutex;

struct Session {
    on: bool,
    records: Mutex<Vec<(String, u64, u64)>>,
}

impl SavingsSession for Session {
    fn counts(&self) -> bool {
        true
    }

    fn line_on(&self) -> bool {
        self.on
    }

    fn credit(&self, files: &[(String, String)]) -> Vec<String> {
        files.iter().map(|(path, _)| path.clone()).collect()
    }

    fn record(&self, _: &Path, verb: &str, output: u64, baseline: u64) {
        self.records.lock().unwrap().push((verb.to_owned(), output, baseline));
    }
}

#[test]
fn zut_with_cli_tokens_saved() {
    let dir = TempDir::new("cli-saved");
    std::fs::write(dir.join("a.rs"), "abcd".repeat(10)).unwrap();
    let object = "{\n  \"x\": 1\n}\n";
    let saved = r#"{
  "x": 1,
  "saved": {
    "files": 1,
    "baseline_chars": 40,
    "output_chars": 12,
    "baseline_tokens": 10,
    "output_tokens": 3,
    "tokens_saved": 7,
    "percent": 70
  }
}
"#;
    for (on, json, input, expected, tokens) in [
        (true, false, "abc\n", "[ccting] saved ≈ 9 tokens (estimate)\nabc\n", 1),
        (false, false, "abc\n", "abc\n", 1),
        (true, true, object, saved, 3),
        (false, true, object, saved, 3),
        (true, true, "[]\n", "[]\n", 1),
    ] {
        let session = Session { on, records: Mutex::default() };
        let out = with_cli_tokens_saved(
            input.as_bytes().to_vec(), json, &dir.path, &["a.rs".into()], "query", Some(&session),
        );
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{on} {input:?}");
        assert_eq!(session.records.into_inner().unwrap(), [("query".to_string(), tokens, 10)]);
    }
}
