use extract_preparse_c::pre_parse_c;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&pre_parse_c(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn sp(n: usize) -> String {
    " ".repeat(n)
}

#[test]
fn blanks_listed_annotations_as_words_but_not_before_arguments() {
    let init = "static int __init audit_init(void)";
    assert_eq!(run(init), init.replace("__init", &sp(6)));
    let user = "void __user *buf; int x __ro_after_init;";
    assert_eq!(run(user), user.replace("__user", &sp(6)).replace("__ro_after_init", &sp(15)));
    for src in ["__u32 count;", "__init(8) int x;", "my__init y;", "__initx z;"] {
        assert_eq!(run(src), src);
    }
}

#[test]
fn rewrites_container_of_only_alongside_an_annotation() {
    // A line break before the arguments keeps the later generic type pass from
    // blanking the same keyword even in the unannotated control.
    let src = "p = container_of\n(ptr, struct foo, m);";
    assert_eq!(run(src), src);
    let with = format!("static void __init f(void) {{ {src} }}");
    assert_eq!(run(&with), with.replace("__init", &sp(6)).replace("struct foo", "       foo"));
}
