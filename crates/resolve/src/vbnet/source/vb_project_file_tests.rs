// codechi:test rit
use super::vb_project_file;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:616, :658: the listing is on disk under the project root; with none there is no file.
#[test]
fn zut_vb_project_file_without_root_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App.vbproj", "<Project />");
    for dir in ["", "src"] {
        assert_eq!(vb_project_file(dir, &ctx), None, "{dir:?}");
    }
}
