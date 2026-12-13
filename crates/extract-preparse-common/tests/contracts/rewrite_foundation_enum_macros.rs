use extract_preparse_common::shared::rewrite_foundation_enum_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&rewrite_foundation_enum_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn rewrites_in_place_and_leaves_the_define_and_comments_alone() {
    // The fork's foundation-enum-macros test, LF and CRLF.
    for eol in ["\n", "\r\n"] {
        let source = [
            "#define NS_ENUM(_type, _name) enum _name : _type _name; enum _name : _type",
            "// typedef NS_ENUM(NSInteger, InAComment) {",
            "typedef NS_ENUM(NSInteger, SDImageCacheType) {",
            "    SDImageCacheTypeNone,",
            "};",
            "",
        ]
        .join(eol);
        let out = run(&source);
        assert_eq!(out.len(), source.len());
        let lines: Vec<&str> = out.split(eol).collect();
        assert_eq!(lines[0], "#define NS_ENUM(_type, _name) enum _name : _type _name; enum _name : _type");
        assert_eq!(lines[1], "// typedef NS_ENUM(NSInteger, InAComment) {");
        assert_eq!(lines[2], "        enum               SDImageCacheType  {");
    }
}

#[test]
fn takes_every_macro_with_or_without_typedef() {
    let sp = |n: usize| " ".repeat(n);
    assert_eq!(run("CF_ENUM(CFIndex, K) {"), format!("enum{}K  {{", sp(13)));
    assert_eq!(run("typedef NS_ERROR_ENUM(Domain,\n  E) {"), format!("{}enum{}\n  E  {{", sp(8), sp(17)));
    assert_eq!(run("typedef NS_ENUM(NSInteger, Fwd);"), format!("{}enum{}Fwd ;", sp(8), sp(15)));
    for src in ["typedef MY_ENUM(int, X) {", "NS_ENUM(a(b), X)", "xNS_ENUM(int, X)"] {
        assert_eq!(run(src), src);
    }
}
