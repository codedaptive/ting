// codechi:test zut
use super::blank_cpp_inline_annotation_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cpp_inline_annotation_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank(s: &str) -> String {
    s.chars().map(|c| if c == '\n' || c == '\r' { c } else { ' ' }).collect()
}

#[test]
fn blanks_unreal_annotations_mid_line() {
    let umeta = "  Value UMETA(DisplayName=\"A (b)\"),";
    assert_eq!(run(umeta), umeta.replace("UMETA(DisplayName=\"A (b)\")", &blank("UMETA(DisplayName=\"A (b)\")")));
    let using = "using FOnNetTick UE_DEPRECATED(5.5, \"x\") = T<void(float)>;";
    assert_eq!(run(using), using.replace("UE_DEPRECATED(5.5, \"x\")", &blank("UE_DEPRECATED(5.5, \"x\")")));
    assert_eq!(run("void f(UPARAM(ref) int& x);"), "void f(            int& x);");
}

#[test]
fn leaves_other_names_and_raw_strings() {
    for src in ["UMETAX(a)", "MY_UMETA(a)", "UPARAM_X(a)"] {
        assert_eq!(run(src), src);
    }
    // The fork's raw-string test.
    let annotation = "UE_DEPRECATED(R\"TAG(\" ) unbalanced ( \" \\\nUE_DEPRECATED(\n)TAG\")";
    let src = format!("using Alias {annotation} = int;\n");
    assert_eq!(run(&src), format!("using Alias {} = int;\n", blank(annotation)));
    let raw = "const char* text = R\"(\r\nUE_DEPRECATED(\r\n)\";\r\n";
    assert_eq!(run(raw), raw);
}
