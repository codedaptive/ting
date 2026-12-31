// codechi:test zut
use super::blank_c_va_arg_type_args;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_va_arg_type_args(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_a_multi_token_type_argument() {
    let sp = |n: usize| " ".repeat(n);
    assert_eq!(run("s = va_arg(ap, const char *);"), format!("s = va_arg(ap{});", sp(14)));
    assert_eq!(run("n = va_arg(args,\n unsigned long);"), format!("n = va_arg(args \n{});", sp(14)));
    // The fork rebuilds the call without the blanks before `(`, so the text gets shorter.
    assert_eq!(run("va_arg (ap, const char *)"), format!("va_arg(ap{})", sp(14)));
}

#[test]
fn leaves_single_tokens_and_function_pointer_types() {
    for src in ["va_arg(ap, int)", "va_arg(ap, foo_t )", "va_arg(ap, void (*)(int))", "my_va_arg(ap, const char *)"] {
        assert_eq!(run(src), src);
    }
}
