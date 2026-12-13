use extract_preparse_c::pre_parse_c;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&pre_parse_c(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn rewrites_into_the_declaration_keeping_the_name_and_tail_offsets() {
    let src = "static DEFINE_PER_CPU(struct cpuhp_cpu_state, cpuhp_state) = {\r\n";
    let out = run(src);
    assert_eq!(out.len(), src.len());
    assert!(out.starts_with("static struct cpuhp_cpu_state "));
    assert_eq!(out.find("cpuhp_state)"), None);
    assert_eq!(out.rfind("cpuhp_state"), src.rfind("cpuhp_state"));
    assert_eq!(&out[out.len() - 5..], "= {\r\n");
    // The fork's torture.c shape.
    let want = format!("static struct conn{}cpuhp_state  = {{", " ".repeat(17));
    assert_eq!(run("static DEFINE_PER_CPU(struct conn, cpuhp_state) = {"), want);
}

#[test]
fn only_prefixed_two_argument_initializers_become_declarations() {
    // A prefixed call ending in a semicolon is blanked before the initializer pass.
    let declaration = "static DEFINE_X(struct a, b);";
    assert_eq!(run(declaration), " ".repeat(declaration.len()));
    // A bare call only has its type keyword blanked.
    assert_eq!(run("DEFINE_X(struct a, b) = {"), "DEFINE_X(       a, b) = {");
    for src in [
        "static DEFINE_X(a, b, c) = {",
        "static DEFINE_X(1 + 2, b) = {",
        "static DEFINE_X(\"s\", b) = {",
    ] {
        assert_eq!(run(src), src);
    }
}
