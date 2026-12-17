// codechi:test rit
use super::RustFramework;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::FrameworkResolver;
use ::shared::Language;

mod integration {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn zit_extract_stamps_every_node_with_the_same_clock_time() {
        let source = "#[post(\"/attribute\")]\nfn create() {}\n.route(\"/axum\", get(list));\nweb::resource(\"/actix\").to(show)";
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let result = RustFramework.extract("a.rs", source);
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert!(result.nodes.len() >= 2);
        let timestamp = result.nodes[0].updated_at;
        assert!((before..=after).contains(&timestamp));
        assert!(result.nodes.iter().all(|node| node.updated_at == timestamp));
    }
}

#[test]
fn root_manifest_is_the_only_detection_probe() {
    let rust = RustFramework;
    assert_eq!(rust.name(), "rust");
    assert_eq!(rust.languages(), Some([Language::Rust].as_slice()));
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("member/Cargo.toml", "");
    assert_eq!(rust.detect(&ctx), Ok(false));
    ctx.add_disk_file("Cargo.toml", "");
    assert_eq!(rust.detect(&ctx), Ok(true));
}
