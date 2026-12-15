use super::kotlin_units as run;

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
