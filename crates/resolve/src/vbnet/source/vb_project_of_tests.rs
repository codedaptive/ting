// codechi:test rit
use super::vb_project_of;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:609-635: no listing without a project root, so no project.
#[test]
fn zut_vb_project_of_without_root_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App.vbproj", "<Project />");
    for file in ["A.vb", "src/A.vb"] {
        assert_eq!(vb_project_of(file, &ctx), None, "{file}");
    }
}
