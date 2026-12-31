// codechi:test zut
use super::is_c_return_type_macro;

/// Whether the column-0 call that starts the line at `line_start` of `text` is a return type, the offsets taken as
/// `blank_annotation_macro_calls` hands them over: the `(`, past the `)`, and the next code.
fn check_at(text: &str, line_start: usize) -> bool {
    let open = line_start + text[line_start..].find('(').unwrap();
    let end = open + text[open..].find(')').unwrap() + 1;
    let next = end + text[end..].find(|c: char| !c.is_whitespace()).unwrap();
    is_c_return_type_macro(text.as_bytes(), line_start, open, end, next)
}

fn check(text: &str) -> bool {
    check_at(text, 0)
}

#[test]
fn a_type_argument_and_a_bare_declarator_make_a_return_type() {
    assert!(check("EXPORT(char *) make_name(int id)\n{"));
    assert!(check("GIT_EXTERN(const char *) git_name(int id);"));
    assert!(check("EXPORT(int) f(int a) __attribute__((warn_unused_result)) NONNULL(1);"));
}

#[test]
fn markup_is_no_return_type() {
    assert!(!check("ATTR_FORMAT(1, 2) void log_line(const char *fmt);"));
    assert!(!check("REDIS_NO_SANITIZE(\"bounds\") int key_slot(void);"));
    assert!(!check("ATTR(x) void f(void);"));
    assert!(!check("EXPORT(int) f(int a) = 3;"));
}

#[test]
fn a_type_on_the_line_above_makes_the_macro_an_attribute() {
    let jemalloc = "unsigned long\nATTR(pure) usable_size(const void *ptr)\n{";
    assert!(!check_at(jemalloc, jemalloc.find("ATTR").unwrap()));
    let commented = "size_t JEMALLOC_NOTHROW // attr\nEXPORT(int) f(void);";
    assert!(!check_at(commented, commented.find("EXPORT").unwrap()));
    for above in ["int x; // done\n", "#include <x.h>\n", "\n"] {
        let text = format!("{above}EXPORT(int) f(void);");
        assert!(check_at(&text, above.len()), "{above:?}");
    }
}
