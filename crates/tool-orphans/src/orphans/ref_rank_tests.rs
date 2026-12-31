// codechi:test zut
use crate::orphans::ref_rank;

#[test]
fn ranks_qualified_container_then_own_file_then_other_file() {
    let containers = vec!["Bx".to_string()];
    assert_eq!(ref_rank("other::Bx::bx_open", "z.rs", "a.rs", &containers), 0);
    assert_eq!(ref_rank("self.cmd.Bx.bx_open", "z.rs", "a.rs", &containers), 0);
    assert_eq!(ref_rank("other::NotBx::bx_open", "z.rs", "a.rs", &containers), 2);
    assert_eq!(ref_rank("other::bx_open", "a.rs", "a.rs", &containers), 1);
    assert_eq!(ref_rank("other::bx_open", "z.rs", "a.rs", &containers), 2);
}
