// codechi:test zut
use super::blank_c_sandwiched_annotations;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_sandwiched_annotations(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_an_annotation_between_storage_and_type() {
    let tick = "static notrace void tick(void);";
    assert_eq!(run(tick), tick.replace("notrace", "       "));
    let arm = "extern nokprobe_inline void arm(void);";
    assert_eq!(run(arm), arm.replace("nokprobe_inline", &" ".repeat(15)));
    for src in ["static notrace = 1;", "int notrace void f();", "static noinlinex void f();"] {
        assert_eq!(run(src), src);
    }
}
