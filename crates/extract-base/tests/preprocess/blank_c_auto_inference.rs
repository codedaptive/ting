use super::c as run;

#[test]
fn blanks_c23_auto_and_leaves_the_storage_class_reading() {
    assert_eq!(run("  auto hb = hbr.hb;"), "       hb = hbr.hb;");
    for src in ["auto int x = 1;", "automatic x = 1;", "x_auto y = 2;", "auto\nx = 1;"] {
        assert_eq!(run(src), src);
    }
}
