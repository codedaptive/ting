// codechi:test rit
use std::collections::HashMap;
use std::path::Path;

use super::{extract_one, FileOutcome};
use ::source_files::hash_content;
use ::source_files::MAX_SOURCE_FILE_SIZE_BYTES;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::Severity;
use ::repo_state::git::temp_dir;

fn write(root: &Path, rel: &str, body: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

fn one(root: &Path, rel: &str) -> super::FileBundle {
    extract_one(root, rel, &HashMap::new(), 1_700_000_000_000, &[])
}

#[test]
fn rit_a_kernel_file_gives_its_nodes_and_a_record_stamped_with_the_clock() {
    let root = temp_dir("extract-one-rust");
    let body = "pub fn greet() { helper(); }\nfn helper() {}\n";
    write(&root, "src/lib.rs", body.as_bytes());
    let bundle = one(&root, "src/lib.rs");
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert!(bundle
        .nodes
        .iter()
        .any(|n| n.name == "greet" && n.kind == NodeKind::Function));
    assert!(
        bundle.nodes.iter().all(|n| n.updated_at == 1_700_000_000_000),
        "nodes carry the build's clock"
    );
    let record = bundle.record.unwrap();
    assert_eq!(record.path, "src/lib.rs");
    assert_eq!(record.language, Language::Rust);
    assert_eq!(record.content_hash, hash_content(body));
    assert_eq!(record.indexed_at, 1_700_000_000_000);
    assert_eq!(record.node_count as usize, bundle.nodes.len());
    assert!(bundle.errors.is_empty());
}

#[test]
fn rit_a_mybatis_mapper_goes_through_the_markup_entry() {
    let root = temp_dir("extract-one-mybatis");
    let xml = "<?xml version=\"1.0\"?>\n<mapper namespace=\"com.acme.UserMapper\">\n  <select id=\"findUser\">select 1</select>\n</mapper>\n";
    write(&root, "res/UserMapper.xml", xml.as_bytes());
    let bundle = one(&root, "res/UserMapper.xml");
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert!(
        bundle.nodes.iter().any(|n| n.name.contains("findUser")),
        "{:?}",
        bundle.nodes
    );
    assert_eq!(bundle.record.unwrap().language, Language::Xml);
}

#[test]
fn rit_a_file_level_language_is_recorded_without_nodes_or_errors() {
    let root = temp_dir("extract-one-yaml");
    write(&root, "config.yaml", b"key: value\n");
    let bundle = one(&root, "config.yaml");
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert!(bundle.nodes.is_empty());
    let record = bundle.record.unwrap();
    assert_eq!(
        (record.language, record.node_count, record.errors),
        (Language::Yaml, 0, None)
    );
}

#[test]
fn rit_a_language_no_extractor_serves_is_recorded_with_a_warning() {
    let root = temp_dir("extract-one-unknown");
    write(&root, "notes.txt", b"Notes\n");
    let bundle = one(&root, "notes.txt");
    assert_eq!(bundle.outcome, FileOutcome::Unsupported);
    assert!(bundle.nodes.is_empty());
    assert_eq!(bundle.errors.len(), 1);
    assert_eq!(bundle.errors[0].severity, Severity::Warning);
    let record = bundle.record.unwrap();
    assert_eq!((record.language, record.node_count), (Language::Unknown, 0));
    assert_eq!(record.errors.unwrap()[0].code.as_deref(), Some("no_extractor"));
}

#[test]
fn rit_a_component_language_goes_through_the_markup_entry() {
    let root = temp_dir("extract-one-vue");
    write(&root, "App.vue", b"<template><div/></template>\n<script>\nexport default { name: 'App' }\n</script>\n");
    let bundle = one(&root, "App.vue");
    assert_eq!(bundle.outcome, FileOutcome::Indexed, "{:?}", bundle.errors);
    assert!(!bundle.nodes.is_empty());
    assert_eq!(bundle.record.unwrap().language, Language::Vue);
}

#[test]
fn rit_rust_kernel_defer_uses_the_recovering_walker() {
    let root = temp_dir("extract-one-rust-defer");
    write(&root, "broken.rs", b"fn broken( {\n");
    let bundle = one(&root, "broken.rs");
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert_eq!(bundle.nodes.len(), 1);
    assert_eq!(bundle.errors.iter().map(|e| e.code.as_deref()).collect::<Vec<_>>(), [Some("parse_error")]);
    assert_eq!(bundle.record.unwrap().node_count, 1);
}

#[test]
fn rit_a_language_without_a_walker_retains_the_defer_error() {
    let root = temp_dir("extract-one-defer");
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
fn rit_an_oversize_file_is_recorded_under_its_stamp_with_the_size_warning() {
    let root = temp_dir("extract-one-oversize");
    let size = MAX_SOURCE_FILE_SIZE_BYTES as usize + 1;
    write(&root, "big.rs", &vec![b' '; size]);
    let bundle = one(&root, "big.rs");
    assert_eq!(bundle.outcome, FileOutcome::Oversize);
    assert!(bundle.nodes.is_empty());
    assert_eq!(bundle.errors[0].code.as_deref(), Some("size_exceeded"));
    assert_eq!(bundle.record.unwrap().size, size as u64);
}

#[test]
fn rit_a_missing_file_is_a_read_error_without_a_record() {
    let root = temp_dir("extract-one-missing");
    let bundle = one(&root, "gone.rs");
    assert_eq!(bundle.outcome, FileOutcome::ReadError);
    assert!(bundle.record.is_none());
    assert_eq!(bundle.errors[0].code.as_deref(), Some("read_error"));
    assert_eq!(bundle.errors[0].severity, Severity::Error);
}

#[test]
fn rit_a_ts_file_that_is_a_video_stream_is_skipped_without_a_record() {
    let root = temp_dir("extract-one-mpeg");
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
fn rit_every_reference_carries_its_file_path_and_language() {
    // The fork's `filePath: ref.filePath ?? filePath, language: ref.language ?? language`: without them the store
    // writes `''` and `'unknown'`, and resolution treats the reference as cross-language.
    let root = temp_dir("extract-one-references");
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
fn rit_frameworks_run_after_successful_language_extraction() {
    use std::sync::Arc;
    use super::index_test_support::Fake;
    use ::resolve::frameworks::FrameworkResolver;
    let root = temp_dir("extract-one-framework");
    let source = "func app() {}\n";
    write(&root, "App.swift", source.as_bytes());
    let fake = Fake::new("framework", false);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let bundle = extract_one(&root, "App.swift", &HashMap::new(), 42, &frameworks);
    assert_eq!(bundle.outcome, FileOutcome::Indexed);
    assert_eq!(bundle.nodes.last().unwrap().name, "framework");
    assert_eq!(bundle.references.last().unwrap().reference_name, "framework");
    assert_eq!(*fake.seen.lock().unwrap(), [("App.swift".into(), source.into())]);
}

#[test]
fn rit_frameworks_do_not_run_for_oversize_or_language_errors() {
    use std::sync::Arc;
    use super::index_test_support::Fake;
    use ::resolve::frameworks::FrameworkResolver;
    let root = temp_dir("extract-one-framework-errors");
    write(&root, "big.swift", &vec![b' '; MAX_SOURCE_FILE_SIZE_BYTES as usize + 1]);
    write(&root, "broken.go", b"func broken( {\n");
    let fake = Fake::new("framework", false);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let big = extract_one(&root, "big.swift", &HashMap::new(), 42, &frameworks);
    let broken = extract_one(&root, "broken.go", &HashMap::new(), 42, &frameworks);
    assert_eq!(big.outcome, FileOutcome::Oversize);
    assert_eq!(broken.outcome, FileOutcome::Deferred);
    assert!(big.nodes.is_empty() && broken.nodes.is_empty());
    assert!(fake.seen.lock().unwrap().is_empty());
}
