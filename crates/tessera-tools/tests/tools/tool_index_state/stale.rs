use super::*;

pub(super) fn zit_index_state_stale_callers_all_files() {
    let repo = IndexedRepo::new("stale-many", &[
        ("src/a.ts", "export function crossTarget() { return 1; }\nexport function localCaller() { crossTarget(); }\n"),
        ("src/b.ts", "export function callerB() { crossTarget(); }\n"),
        ("src/c.ts", "export function callerC() { crossTarget(); }\n"),
        ("src/d.ts", "export function callerD() { crossTarget(); }\n"),
        ("src/e.ts", "export function callerE() { crossTarget(); }\n"),
        ("src/f.ts", "export function callerF() { crossTarget(); }\n"),
    ]);
    finish(&writer(repo.root()), REVISION);
    for path in ["src/a.ts", "src/b.ts", "src/c.ts", "src/d.ts", "src/e.ts", "src/f.ts"] {
        let path = repo.root().join(path);
        let original = std::fs::metadata(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let changed = text.replace("crossTarget", "crossTargex");
        assert_eq!(text.len(), changed.len());
        std::fs::write(&path, changed).unwrap();
        std::fs::OpenOptions::new().write(true).open(&path).unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(original.modified().unwrap())).unwrap();
    }
    let writes = writer(repo.root()).write_count().unwrap();
    let result = handle_callers(&repo.project(), json!({"symbol":"crossTarget"}).as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    for caller in ["callerB", "callerC", "callerD", "callerE", "callerF"] {
        assert!(text.contains(caller), "{text}");
    }
    let mut used = vec!["src/a.ts"];
    for line in text.lines().filter(|line| line.starts_with("- ")) {
        let path = line.rsplit_once(" - ").unwrap().1.rsplit_once(':').unwrap().0;
        if !used.contains(&path) { used.push(path); }
    }
    let mut sorted = used.clone();
    sorted.sort();
    assert_eq!(sorted, ["src/a.ts", "src/b.ts", "src/c.ts", "src/d.ts", "src/e.ts", "src/f.ts"]);
    assert!(text.contains(&format!("6 files differ on disk from the index: {}, +1 more", used[..5].join(", "))), "{text}");
    let stale = used.iter().map(|path| format!("Stale: {path}\n")).collect::<String>();
    assert!(text.ends_with(&format!("\n{stale}Index: {REVISION} write {writes}")), "{text}");
}

pub(super) fn zit_index_state_orphans_stale_files_json_report() {
    let repo = BlastRepo::new("stale-orphans-report");
    let caller = "export function crossCaller() { crossTarget(); }\n";
    repo.write("z.ts", caller);
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("a.ts", "export function crossTarget() { return 1; }\n");
    repo.commit("add target");
    repo.write("z.ts", "export function crossCaller() { crossTarget(); } // indexed\n");
    repo.index();
    repo.write("z.ts", caller);
    let result = handle_orphans(&repo.project(), json!({"base":"base", "format":"json"}).as_object().unwrap(), None);
    assert!(!result.is_error, "{:?}", result.content);
    let value: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["staleFiles"], json!(["z.ts"]));
    assert_eq!(value["guessed"][0]["name"], "crossTarget");
}

pub(super) fn orphan_guidance(format: &str) {
    let repo = BlastRepo::new("stale-orphans");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned() {}\n");
    repo.commit("add");
    repo.index();
    let head = Command::new("git").current_dir(&repo.root).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    let revision = String::from_utf8(head.stdout).unwrap().trim().to_owned();
    let writes = finish(&writer(&repo.root), &revision);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn changed() {}\n");
    let args = if format == "refusal" { json!({}) } else { json!({"base":"base", "format":format}) };
    let result = handle_orphans(&repo.project(), args.as_object().unwrap(), None);
    let text = &result.content[0].text;
    if format == "refusal" {
        assert!(text.contains("base"), "{text}");
        assert!(!text.contains("Index:"), "{text}");
    } else if format == "json" {
        let parsed = serde_json::from_str::<Value>(text);
        assert!(parsed.is_ok(), "expected JSON object, got: {text}");
        let value = parsed.unwrap();
        assert!(value["message"].as_str().unwrap().starts_with("✗ the index has not caught up with 1 file: src/lib.rs. Let it sync"));
        assert_eq!(value["completeness"], json!({"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/lib.rs"},{"kind":"not-run","detail":"query not run: the index has not caught up with 1 file"}]}));
        assert_eq!(value["indexState"], json!([{"folder":repo.root.to_string_lossy(),"revision":revision,"writes":writes}]));
        assert_eq!(value["staleFiles"], json!(["src/lib.rs"]));
        let keys = ["\"message\"", "\"completeness\"", "\"indexState\"", "\"staleFiles\""];
        let positions: Vec<_> = keys.iter().map(|key| text.find(key).unwrap()).collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
        assert!(text.starts_with("{\n  \"message\": "), "{text}");
        assert!(text.ends_with("}\n"), "{text}");
    } else {
        assert!(text.starts_with("✗ the index has not caught up with 1 file: src/lib.rs. Let it sync"), "{text}");
        assert!(text.ends_with(&format!("\n\nMay be missing edges: 1 file differs on disk from the index: src/lib.rs; query not run: the index has not caught up with 1 file\nStale: src/lib.rs\nIndex: {revision} write {writes}")), "{text}");
    }
}
