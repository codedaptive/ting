// codechi:test zut
use super::workspace_member_dirs::workspace_member_dirs;
use crate::rust::{RustCx, RustMemo};
use ::resolve_base::context::MemoryContext;

#[test]
fn workspace_member_dirs_normalizes_in_map_order() {
    for (members, expected) in [
        (r#"["."]"#, vec![""]),
        (r#"["./z", ".", "app"]"#, vec!["z", "", "app"]),
    ] {
        let mut ctx = MemoryContext::default();
        let root = format!("[package]\nname = \"root\"\n[workspace]\nmembers = {members}\n");
        ctx.add_disk_file("Cargo.toml", &root);
        ctx.add_disk_file("./Cargo.toml", &root);
        ctx.add_disk_file("./z/Cargo.toml", "[package]\nname = \"z\"\n");
        ctx.add_disk_file("app/Cargo.toml", "[package]\nname = \"app\"\n");
        let cx = RustCx { ctx: &ctx, memo: &RustMemo::default() };
        assert_eq!(workspace_member_dirs(cx), expected, "{members}");
    }
}
