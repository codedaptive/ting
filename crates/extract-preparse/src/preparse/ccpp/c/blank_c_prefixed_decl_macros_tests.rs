// codechi:test zut
use super::blank_c_prefixed_decl_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_prefixed_decl_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_a_storage_class_declaration_macro_line() {
    let line = "static DEFINE_PER_CPU(struct llist_head, list);";
    assert_eq!(run(&format!("{line}\r\nint x;")), format!("{}\r\nint x;", " ".repeat(line.len())));
    assert_eq!(run("  extern DECLARE_WORK(w, \")\");"), " ".repeat(30));
    // The fork's raw-string test.
    let macro_line = "static DECLARE_THING(R\"TAG(\" ) unbalanced ( \")TAG\");";
    let tail = "\nint helper_after(void) {}\n";
    assert_eq!(run(&format!("{macro_line}{tail}")), format!("{}{tail}", " ".repeat(macro_line.len())));
}

#[test]
fn leaves_initializers_unprefixed_and_multi_line_forms() {
    for src in ["static DEFINE_PER_CPU(struct c, s) = {", "DEFINE_MUTEX(lock);", "static DEFINE_X(a,\n b);", "static Ab(x);"] {
        assert_eq!(run(src), src);
    }
}
