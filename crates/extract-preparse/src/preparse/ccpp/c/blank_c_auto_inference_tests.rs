// codechi:test zut
use super::blank_c_auto_inference;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_auto_inference(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_c23_auto_and_leaves_the_storage_class_reading() {
    assert_eq!(run("  auto hb = hbr.hb;"), "       hb = hbr.hb;");
    for src in ["auto int x = 1;", "automatic x = 1;", "x_auto y = 2;", "auto\nx = 1;"] {
        assert_eq!(run(src), src);
    }
}
