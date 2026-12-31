// codechi:test zut
use super::blank_kotlin_fun_interface;

fn run(source: &str) -> Vec<u16> {
    blank_kotlin_fun_interface(&source.encode_utf16().collect::<Vec<_>>())
}

#[test]
fn blanks_fun_after_declaration_modifiers() {
    assert_eq!(run("  public actual fun interface Reply {}"), "  public actual     interface Reply {}".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_non_declarations_and_longer_words() {
    for source in ["val x = fun interface Reply", "open fun interface Reply", "fun interfaces X"] {
        assert_eq!(run(source), source.encode_utf16().collect::<Vec<_>>());
    }
}

#[test]
fn leaves_source_without_interface() {
    assert_eq!(run("fun main() {}"), "fun main() {}".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn keeps_utf16_offsets_after_supplementary_character() {
    let out = run("// 😀\nfun interface X");
    assert_eq!(out, "// 😀\n    interface X".encode_utf16().collect::<Vec<_>>());
    assert_eq!(out.len(), 21);
}

#[test]
fn matches_the_fork_on_tabs_and_stacked_modifiers() {
    // Expected output from the fork's compiled `blankKotlinFunInterface` (4fdda779) on the same input.
    let source = "internal expect fun  interface X\n\tfun\tinterface Y\nfun interfaceX";
    let expected = "internal expect      interface X\n\t   \tinterface Y\nfun interfaceX";
    assert_eq!(run(source), expected.encode_utf16().collect::<Vec<_>>());
}
