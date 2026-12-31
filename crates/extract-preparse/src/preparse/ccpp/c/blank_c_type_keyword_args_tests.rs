// codechi:test zut
use super::blank_c_type_keyword_args;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_type_keyword_args(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_the_keyword_of_a_bare_type_argument() {
    assert_eq!(run("p = kzalloc_obj(struct bpf_opts);"), "p = kzalloc_obj(       bpf_opts);");
    assert_eq!(run("DEFINE_PER_CPU(struct task_struct *, ksoftirqd);"), "DEFINE_PER_CPU(       task_struct  , ksoftirqd);");
    assert_eq!(run("x = list_first_entry(&p,\n\t\tstruct async_entry, list);"), "x = list_first_entry(&p,\n\t\t       async_entry, list);");
    assert_eq!(run("return f(union u);"), "return f(      u);");
    // The fork's raw-string test.
    let literal = "R\"TAG(\" ), struct Fake, ( \")TAG\"";
    assert_eq!(run(&format!("take({literal}, struct RealType);")), format!("take({literal},        RealType);"));
}

#[test]
fn leaves_declarations_casts_and_excluded_heads() {
    for src in ["int wf(struct a, struct b);", "f((struct T *)p);", "sizeof(struct T)", "TP_PROTO(struct foo *bar)", "char *g(struct x);"] {
        assert_eq!(run(src), src);
    }
}

#[test]
fn an_astral_character_before_shifts_the_blank_as_in_the_fork() {
    // The fork indexes an array of code points with UTF-16 offsets: one astral character before the call moves the
    // blank one place right in the text (code point 9 is the `t` of `struct`).
    assert_eq!(run("/*🌿*/ f(struct T);"), "/*🌿*/ f(s      T);");
}
