use project_fake::{open_fake_project, Table};
use std::path::Path;
use tool_protocol::contracts;

#[test]
fn opens() {
    for root in [Path::new("/repo"), Path::new("/another/root")] {
        contracts::projects(&Table, root);
    }
}

#[test]
fn fake_handle() {
    for root in [Path::new(""), Path::new("/missing/path")] {
        let handle = open_fake_project()(root).unwrap();
        contracts::project_handle(handle.as_ref(), root);
    }
}
