// codechi:test zut
use super::blank_c_parameterized_annotation_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_parameterized_annotation_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn sp(n: usize) -> String {
    " ".repeat(n)
}

#[test]
fn blanks_the_annotation_with_its_arguments() {
    assert_eq!(run("struct file *f __free(fput) = NULL;"), format!("struct file *f {}= NULL;", sp(13)));
    assert_eq!(run("static void __printf(4, 0) log_it(void);"), format!("static void {} log_it(void);", sp(14)));
    assert_eq!(run("int x __aligned(sizeof(struct y));"), format!("int x {};", sp(27)));
    // A whole-line field takes its `;` too.
    assert_eq!(run("  __bpf_md_ptr(struct m *, meta);\n"), format!("  {}\n", sp(31)));
}

#[test]
fn leaves_helpers_deep_nesting_and_raw_arguments() {
    for src in ["x = __hash(key);", "int y __aligned(f(g(1)));", "my__free(x);"] {
        assert_eq!(run(src), src);
    }
    // The fork's raw-string test.
    let annotation = "__section(R\"TAG(\" ) unbalanced ( \" \\\nUE_DEPRECATED(\n)TAG\")";
    let src = format!("static void {annotation} helper_after(void) {{}}\n");
    let blank: String = annotation.chars().map(|c| if c == '\n' { c } else { ' ' }).collect();
    assert_eq!(run(&src), format!("static void {blank} helper_after(void) {{}}\n"));
}
