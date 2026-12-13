use project_fake::Table;
use std::path::Path;

#[test]
fn opens() {
    for root in [Path::new("/repo"), Path::new("/repo/sub")] {
        tool_protocol::contracts::projects(&Table, root);
    }
}
