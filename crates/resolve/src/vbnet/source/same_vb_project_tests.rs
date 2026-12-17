// codechi:test zut
use super::same_vb_project;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:637-641: a file in no project shares none, not even with itself.
#[test]
fn zut_same_vb_project_without_root_is_false() {
    let ctx = MemoryContext::default();
    for (a, b) in [("A.vb", "A.vb"), ("A.vb", "B.vb")] {
        assert!(!same_vb_project(a, b, &ctx), "{a} {b}");
    }
}
