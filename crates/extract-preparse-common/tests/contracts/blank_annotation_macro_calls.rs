use extract_preparse_common::shared::blank_annotation_macro_calls;

fn run(s: &str, keep_c_return_types: bool) -> String {
    String::from_utf16_lossy(&blank_annotation_macro_calls(&s.encode_utf16().collect::<Vec<u16>>(), keep_c_return_types))
}

fn blank(s: &str) -> String {
    s.chars().map(|c| if c == '\n' || c == '\r' { c } else { ' ' }).collect()
}

#[test]
fn blanks_markup_before_a_declaration_and_leaves_statements() {
    let src = "  UPROPERTY(EditAnywhere, Category = \"A)\")\n  float X;\n  CHECK(x);\n  MAKE(a) + 1;\n  ab(x) y;\n";
    let want = format!("  {}\n  float X;\n  CHECK(x);\n  MAKE(a) + 1;\n  ab(x) y;\n", blank("UPROPERTY(EditAnywhere, Category = \"A)\")"));
    assert_eq!(run(src, false), want);
    assert_eq!(run("GENERATED_BODY()\r\n~Foo();", false), format!("{}\r\n~Foo();", blank("GENERATED_BODY()")));
}

#[test]
fn c_keeps_a_macro_that_is_the_return_type() {
    // The fork's c-macro-return-types fixture (#2470).
    let src = "EXPORT(char *) make_name(int id)\n{\n}\nEXPORT(const char *)\nlabel_for(int id)\n{\n}\n\
               EXPORT(int) checked_sum(int a, int b) __attribute__((warn_unused_result));\n\
               ATTR_FORMAT(1, 2)\nvoid log_line(const char *fmt, ...)\n{\n}\n\
               REDIS_NO_SANITIZE(\"bounds\")\nint key_slot(const char *key)\n{\n}\n\
               unsigned long\nATTR(pure)\nusable_size(const void *ptr)\n{\n}\n";
    let out = run(src, true);
    for kept in ["EXPORT(char *) make_name", "EXPORT(const char *)\nlabel_for", "EXPORT(int) checked_sum"] {
        assert!(out.contains(kept), "{kept}");
    }
    for gone in ["ATTR_FORMAT", "REDIS_NO_SANITIZE", "ATTR(pure)"] {
        assert!(!out.contains(gone), "{gone}");
    }
    // C++ blanks all of them.
    assert!(!run(src, false).contains("EXPORT"));
}

#[test]
fn raw_string_arguments_neither_unbalance_nor_hide_a_call() {
    // The fork's cpp-raw-string-preparse-1505 test.
    let annotation = "ANNOTATE(R\"TAG(\" ) unbalanced ( \" \\\nUE_DEPRECATED(\n)TAG\")";
    let tail = "\nint helper_after() { return 1; }\n";
    assert_eq!(run(&format!("{annotation}{tail}"), false), format!("{}{tail}", blank(annotation)));
    for prefix in ["R", "LR", "u8R", "uR", "UR"] {
        let src = format!("const auto* text = {prefix}\"TAG(\nDECLARE_THING(\n\"quoted ) text\"\n)OTHER\"\nvalue\n)TAG\";\n");
        assert_eq!(run(&src, false), src, "{prefix}");
    }
    let unterminated = "const char* text = R\"TAG(\nUE_DEPRECATED(1)\nint example;";
    assert_eq!(run(unterminated, false), unterminated);
}
