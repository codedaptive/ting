// codechi:test zut
use super::blank_kotlin_qualified_receivers;

fn run(source: &str) -> Vec<u16> {
    blank_kotlin_qualified_receivers(&source.encode_utf16().collect::<Vec<_>>())
}

#[test]
fn blanks_qualified_receiver_prefix() {
    assert_eq!(run("val f: DatabaseConfig.Builder.() -> Unit"), "val f:                Builder.() -> Unit".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_single_receiver_and_regular_qualified_name() {
    let source = "val f: Builder.() -> Unit; val x = pkg.Member";
    assert_eq!(run(source), source.encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_source_without_receiver_trigger() {
    assert_eq!(run("val x = pkg.Member"), "val x = pkg.Member".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn keeps_utf16_offsets_after_supplementary_character() {
    let out = run("😀 A.B.() -> Unit");
    assert_eq!(out, "😀   B.() -> Unit".encode_utf16().collect::<Vec<_>>());
    assert_eq!(out.len(), 17);
}

#[test]
fn matches_the_fork_on_type_arguments_and_word_boundaries() {
    // Expected output from the fork's compiled `blankKotlinQualifiedReceivers` (4fdda779) on the same input.
    let source = "val f: a.b<T>.c.d.() -> Unit; x.y.z(); A<B<C>>.D.() ; _x.Y.(); 1a.B.C.()";
    let expected = "val f:          d.() -> Unit; x.y.z(); A<B<C>>.D.() ;    Y.(); 1a.  C.()";
    assert_eq!(run(source), expected.encode_utf16().collect::<Vec<_>>());
}
