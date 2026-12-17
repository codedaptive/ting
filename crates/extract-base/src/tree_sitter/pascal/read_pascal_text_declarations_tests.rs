// codechi:test zut
use super::read_pascal_text_declarations;
use std::collections::HashMap;

fn read(lines: &[&str], text: &str) -> (String, HashMap<String, Option<String>>) {
    let lines: Vec<String> = lines.iter().map(|line| line.to_string()).collect();
    let mut locals = HashMap::new();
    let decl = read_pascal_text_declarations(&lines, 0, text, &mut locals);
    (decl, locals)
}

fn locals(pairs: &[(&str, &str)]) -> HashMap<String, Option<String>> {
    pairs.iter().map(|(name, ty)| (name.to_string(), Some(ty.to_string()))).collect()
}

// The fork's readPascalTextDeclarations (tree-sitter.ts:10036-10050) called by node on these lines: comments blanked,
// a dotted type's last part, a routine type written out as `procedure`, `:=` no declaration (and the search goes on
// right after it, so `I:=J: TK` declares `j`), up to the body.
#[test]
fn reads_declarations_as_the_fork_does() {
    let (decl, found) = read(
        &[
            "procedure X(A, B: TFoo; var C: Sys.TBar);",
            "  D: Integer; { E: TNo } F: procedure of object;",
            "  G: reference to procedure; H := 1; I:=J: TK;",
            "begin",
        ],
        "(A, B: TFoo; var C: Sys.TBar);",
    );
    assert_eq!(
        decl,
        "(A, B: TFoo; var C: Sys.TBar);\n  D: Integer;   F: procedure of object;\n  G: reference to procedure; H := 1; I:=J: TK;"
    );
    let expected = locals(&[
        ("a", "TFoo"),
        ("b", "TFoo"),
        ("c", "TBar"),
        ("d", "Integer"),
        ("f", "procedure"),
        ("g", "procedure"),
        ("j", "TK"),
    ]);
    assert_eq!(found, expected);
}

// The same, stopping at the next routine header; a `(* … *)` comment spans lines.
#[test]
fn stops_at_the_next_header() {
    let (decl, found) = read(
        &["function Y: Integer;", "var", "  L: array of Byte;", "  (* M: TMulti", "  line *) N: TN;", "procedure Z;", "  O: TO;"],
        ": Integer;",
    );
    assert_eq!(decl, ": Integer;\nvar\n  L: array of Byte;\n    N: TN;");
    assert_eq!(found, locals(&[("l", "array"), ("n", "TN")]));
}
