// codechi:test rit
use super::RustCaller;
use ::resolve_base::context::ResolutionContext;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_fixture_indexes_source_but_keeps_its_manifest_on_disk_only() {
    let p = RustCaller::new();
    assert!(p.ctx.is_indexed_file("src/caller.rs"));
    assert!(!p.ctx.is_indexed_file("Cargo.toml"));
    assert!(p.ctx.file_exists("Cargo.toml"));
}
