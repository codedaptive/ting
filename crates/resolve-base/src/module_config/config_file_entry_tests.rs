// codechi:test zut
use super::config_file_entry;
use crate::context::MemoryContext;

#[test]
fn config_file_entry_cases() {
    let missing = MemoryContext::default();
    assert_eq!(config_file_entry(&missing, "Cargo.toml"), "absent");

    let mut version_one = MemoryContext::default();
    version_one.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\nversion = \"1\"\n");
    let mut version_two = MemoryContext::default();
    version_two.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\nversion = \"2\"\n");
    assert_eq!(
        config_file_entry(&version_one, "Cargo.toml"),
        config_file_entry(&version_two, "Cargo.toml")
    );

    let mut dependency = MemoryContext::default();
    dependency.add_disk_file(
        "Cargo.toml",
        "[package]\nname = \"app\"\n\n[dependencies]\nother = \"1\"\n",
    );
    assert_ne!(
        config_file_entry(&version_one, "Cargo.toml"),
        config_file_entry(&dependency, "Cargo.toml")
    );
}
