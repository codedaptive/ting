use super::{ContractSubject, FileSourceFixture};

pub fn file_source_commit_link_contract(build: impl FnOnce(&FileSourceFixture) -> ContractSubject) {
    super::file_source_link_contract::check_links(&build(&FileSourceFixture::contract()), true);
}
