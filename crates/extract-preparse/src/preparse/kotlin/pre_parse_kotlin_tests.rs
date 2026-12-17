// codechi:test zut
use super::pre_parse_kotlin;

fn run(source: &str) -> Vec<u16> {
    pre_parse_kotlin(&source.encode_utf16().collect::<Vec<_>>())
}

#[test]
fn composes_all_four_kotlin_passes() {
    let source = "fun interface I\nclass X\nconstructor()\nval f: A.B.() -> Unit\n0..<10";
    let expected = "    interface I\nclass X\n           ()\nval f:   B.() -> Unit\n0.. 10";
    assert_eq!(run(source), expected.encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_near_misses_alone() {
    let source = "val s = fun interfaceName\nclass X constructor()\nBuilder.() -> Unit\n0..10";
    assert_eq!(run(source), source.encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_source_without_triggers() {
    assert_eq!(run("fun main() {}"), "fun main() {}".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn keeps_utf16_offsets_after_supplementary_character() {
    let out = run("😀 0..<10");
    assert_eq!(out, "😀 0.. 10".encode_utf16().collect::<Vec<_>>());
    assert_eq!(out.len(), 9);
}
