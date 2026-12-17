// codechi:test rit
use super::{read_vb_project_info, VbProjectInfo};
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:650-675: a file in no project has no root namespace and no project imports.
#[test]
fn zut_read_vb_project_info_without_root_is_empty() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "App.vbproj",
        "<RootNamespace>Acme</RootNamespace><Import Include=\"System\" />",
    );
    let empty = VbProjectInfo { root: vec![], imports: vec![] };
    assert_eq!(read_vb_project_info("A.vb", &ctx), empty);
}
