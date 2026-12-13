use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use shared::test_repo::TempDir;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::Severity;
use ::source_files::hash_content;
use ::source_files::MAX_SOURCE_FILE_SIZE_BYTES;
use index_extract::{extract_one, timed_out_bundle, FileOutcome};

fn write(root: &Path, rel: &str, body: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

fn one(root: &Path, rel: &str) -> index_extract::FileBundle {
    extract_one(root, rel, &HashMap::new(), 1_700_000_000_000, &[])
}

#[test]
fn extraction_preserves_the_file_identity_and_build_clock_across_rows() {
    let root = TempDir::new("extract-one-rust");
    let body = "pub fn greet() { helper(); }\nfn helper() {}\n";
    write(&root, "src/lib.rs", body.as_bytes());
    let bundle = one(&root, "src/lib.rs");
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert!(bundle.nodes.iter().any(|n| n.name == "greet" && n.kind == NodeKind::Function));
    assert!(bundle.nodes.iter().all(|n| n.updated_at == 1_700_000_000_000), "nodes carry the build's clock");
    let record = bundle.record.unwrap();
    assert_eq!(record.path, "src/lib.rs");
    assert_eq!(record.language, Language::Rust);
    assert_eq!(record.content_hash, hash_content(body));
    assert_eq!(record.indexed_at, 1_700_000_000_000);
    assert_eq!(record.node_count as usize, bundle.nodes.len());
    assert!(bundle.errors.is_empty());

    // The fork's `filePath: ref.filePath ?? filePath, language: ref.language ?? language`: without them the store
    // writes `''` and `'unknown'`, and resolution treats the reference as cross-language.
    write(&root, "Sources/App/Model.swift", b"class Model {\n    func load() { save() }\n    func save() {}\n}\n");
    write(&root, "web/app.ts", b"export function render(): void { helper(); }\nfunction helper() {}\n");
    for (rel, language) in [("Sources/App/Model.swift", Language::Swift), ("web/app.ts", Language::Typescript)] {
        let bundle = one(&root, rel);
        assert!(!bundle.references.is_empty(), "{rel}: a call to resolve");
        for r in &bundle.references {
            assert_eq!((r.file_path.as_deref(), r.language), (Some(rel), Some(language)), "{r:?}");
        }
    }
}

#[test]
fn a_mybatis_mapper_goes_through_the_markup_entry() {
    let root = TempDir::new("extract-one-mybatis");
    let xml = "<?xml version=\"1.0\"?>\n<mapper namespace=\"com.acme.UserMapper\">\n  <select id=\"findUser\">select 1</select>\n</mapper>\n";
    write(&root, "res/UserMapper.xml", xml.as_bytes());
    let bundle = one(&root, "res/UserMapper.xml");
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert!(bundle.nodes.iter().any(|n| n.name.contains("findUser")), "{:?}", bundle.nodes);
    assert_eq!(bundle.record.unwrap().language, Language::Xml);
}

#[test]
fn a_kernel_defer_recovers_only_when_the_language_has_a_walker() {
    let root = TempDir::new("extract-one-rust-defer");
    write(&root, "broken.rs", b"fn broken( {\n");
    let bundle = one(&root, "broken.rs");
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert_eq!(bundle.nodes.len(), 1);
    assert_eq!(bundle.errors.iter().map(|e| e.code.as_deref()).collect::<Vec<_>>(), [Some("parse_error")]);
    assert_eq!(bundle.record.unwrap().node_count, 1);

    write(&root, "broken.go", b"func broken( {\n");
    let bundle = one(&root, "broken.go");
    assert_eq!(bundle.outcome, FileOutcome::Deferred);
    assert!(bundle.nodes.is_empty());
    assert_eq!(bundle.errors[0].code.as_deref(), Some("kernel_defer"));
    assert!(bundle.errors[0].message.contains("defer:"));
    let record = bundle.record.unwrap();
    assert_eq!(record.node_count, 0);
    assert_eq!(record.errors.unwrap()[0].code.as_deref(), Some("kernel_defer"));
}

#[test]
fn an_oversize_file_is_recorded_under_its_stamp_with_the_size_warning() {
    let root = TempDir::new("extract-one-oversize");
    let size = MAX_SOURCE_FILE_SIZE_BYTES as usize + 1;
    write(&root, "big.rs", &vec![b' '; size]);
    let bundle = one(&root, "big.rs");
    assert_eq!(bundle.outcome, FileOutcome::Oversize);
    assert!(bundle.nodes.is_empty());
    assert_eq!(bundle.errors[0].code.as_deref(), Some("size_exceeded"));
    assert_eq!(bundle.record.unwrap().size, size as u64);
}

#[test]
fn missing_files_and_video_have_no_row_but_only_a_read_failure_reports_an_error() {
    let root = TempDir::new("extract-one-missing");
    let bundle = one(&root, "gone.rs");
    assert_eq!(bundle.outcome, FileOutcome::ReadError);
    assert!(bundle.record.is_none());
    assert_eq!(bundle.errors[0].code.as_deref(), Some("read_error"));
    assert_eq!(bundle.errors[0].severity, Severity::Error);

    let mut packets = Vec::new();
    // `indexed_text`'s sniff wants a sync byte at the start of 16 consecutive 188-byte packets and control bytes.
    for _ in 0..20 {
        let mut packet = vec![0u8; 188];
        packet[0] = 0x47;
        packets.extend(packet);
    }
    write(&root, "clip.ts", &packets);
    let bundle = one(&root, "clip.ts");
    assert_eq!(bundle.outcome, FileOutcome::Skipped);
    assert!(bundle.record.is_none() && bundle.errors.is_empty());
}

#[test]
fn rit_a_timed_out_file_that_is_gone_is_a_read_error_with_no_record() {
    let dir = TempDir::new("timed-out-bundle-gone");
    let bundle = timed_out_bundle(&dir, "src/gone.rs", &HashMap::new(), 7, Duration::from_secs(30));
    assert_eq!(bundle.outcome, FileOutcome::ReadError);
    assert!(bundle.record.is_none());
}
