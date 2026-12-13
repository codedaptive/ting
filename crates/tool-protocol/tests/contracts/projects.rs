use std::path::Path;
use std::sync::Arc;
use tool_protocol::{ProjectHandle, Projects};

pub(super) struct Table;

struct Handle;

impl ProjectHandle for Handle {
    fn root(&self) -> &Path {
        Path::new("/repo")
    }
}

impl Projects for Table {
    fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        self.open_in(root, Some("process"))
    }

    fn open_in(&self, root: &Path, folder: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        if root != Path::new("/repo") {
            return Err("closed".into());
        }
        match folder {
            None | Some("process" | "other") => Ok(Arc::new(Handle)),
            Some(name) => Err(format!("unavailable: {name}")),
        }
    }
}

fn project_contract(table: &dyn Projects) {
    let root = Path::new("/repo");
    assert_eq!(table.open(root).unwrap().root(), root);
    assert_eq!(table.open(Path::new("/closed")).err().unwrap(), "closed");
    for folder in [None, Some("other")] {
        assert_eq!(table.open_in(root, folder).unwrap().root(), root);
    }
    assert_eq!(
        table.open_in(root, Some("bad")).err().unwrap(),
        "unavailable: bad"
    );
}

#[test]
fn opens() {
    project_contract(&Table);
}
