// codechi:test zut
use std::path::PathBuf;

use super::{file_source_contract, file_source_unnamed_contract, ContractSubject, FileSourceFixture, MemoryFileSource};

#[test]
fn memory_file_source_contract() {
    for (modified_at, has_identity) in [(Some(1_700_000_000_000), true), (None, false)] {
        let build = |fixture: &FileSourceFixture| {
            let root = PathBuf::from("/mem");
            ContractSubject {
                source: Box::new(MemoryFileSource::from_fixture(&root, fixture, modified_at, has_identity)),
                root,
                modified_at,
                has_identity,
                keep: Box::new(()),
            }
        };
        file_source_contract(build);
        file_source_unnamed_contract(build);
    }
}
