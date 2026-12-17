// codechi:test zut
use super::rewrite_newer_kotlin_syntax;

fn run(source: &str) -> Vec<u16> {
    rewrite_newer_kotlin_syntax(&source.encode_utf16().collect::<Vec<_>>())
}

#[test]
fn rewrites_when_guards() {
    assert_eq!(run("is X if ready -> yes\n!in xs if ok -> no"), "is X,   ready -> yes\n!in xs,   ok -> no".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_non_guard_if_and_branch_body_if() {
    for source in ["else if ready -> yes", "is X -> if (ready) yes", "infix if ready -> yes", "val b = x is X if y"] {
        assert_eq!(run(source), source.encode_utf16().collect::<Vec<_>>());
    }
}

#[test]
fn rewrites_only_open_ended_ranges() {
    assert_eq!(run("0..<10; 0..10"), "0.. 10; 0..10".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn blanks_multi_dollar_string_prefixes() {
    assert_eq!(run("val s = $$$\"hello\""), "val s =    \"hello\"".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_multi_dollars_after_word_dollar_or_quote() {
    for source in ["x$$\"hello\"", "\"$$\"hello\"", "abc$$$\"hello\""] {
        assert_eq!(run(source), source.encode_utf16().collect::<Vec<_>>());
    }
}

#[test]
fn rewrites_nullable_receiver_only_before_arrow() {
    assert_eq!(run("Op?.() -> Unit; Op?.(); Op?.() + x"), "Op.( ) -> Unit; Op?.(); Op?.() + x".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_source_without_new_syntax_triggers() {
    assert_eq!(run("fun f() = 0..10"), "fun f() = 0..10".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn keeps_utf16_offsets_after_supplementary_character() {
    let out = run("😀 0..<10");
    assert_eq!(out, "😀 0.. 10".encode_utf16().collect::<Vec<_>>());
    assert_eq!(out.len(), 9);
}

#[test]
fn matches_the_fork_on_guard_edge_cases() {
    // Expected outputs from the fork's compiled `rewriteNewerKotlinSyntax` (4fdda779) on the same inputs.
    let cases = [
        (
            "is X if ready -> yes\r\nin a -> b if c\n  !is Foo<T>? if x(y) -> z\nis A  if(b)\nis \"s\" if x",
            "is X,   ready -> yes\r\nin a -> b if c\n  !is Foo<T>?,   x(y) -> z\nis A,   (b)\nis \"s\",   x",
        ),
        ("is a if b if c -> d", "is a,   b if c -> d"),
        ("is a if", "is a if"),
    ];
    for (source, expected) in cases {
        assert_eq!(run(source), expected.encode_utf16().collect::<Vec<_>>(), "{source:?}");
    }
}

#[test]
fn matches_the_fork_on_dollar_and_nullable_receiver_edge_cases() {
    // Expected outputs from the fork's compiled `rewriteNewerKotlinSyntax` (4fdda779) on the same inputs.
    assert_eq!(
        run("$$$\"a\" x$$\"b\" $$ \"c\" ($$\"d\")"),
        "   \"a\" x$$\"b\" $$ \"c\" (  \"d\")".encode_utf16().collect::<Vec<_>>()
    );
    assert_eq!(
        run("A?.()\n -> B; X>?.()->Y ->?.() -> Z"),
        "A.( )\n -> B; X>.( )->Y ->.( ) -> Z".encode_utf16().collect::<Vec<_>>()
    );
}
