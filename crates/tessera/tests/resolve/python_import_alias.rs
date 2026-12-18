// codechi:test rit
#[rustfmt::skip]
#[path = "promoted_rits/fixture.rs"]
mod fixture;

use ::shared::EdgeKind;
use fixture::Indexed;

#[test]
fn zit_python_from_import_alias_does_not_resolve_to_unrelated_namesake() {
    let index = Indexed::new(
        "python-import-alias-namesake",
        &[
            (
                "tests/test_loop.py",
                "from dan.testing import scheduler as loop\n\ndef run():\n    loop()\n",
            ),
            ("other/runner.py", "def loop():\n    return 1\n"),
        ],
    );
    index.named("other/runner.py", "loop");
    let namesakes: Vec<_> = index
        .edges("tests/test_loop.py", EdgeKind::Imports)
        .into_iter()
        .filter(|(_, target)| target.file_path == "other/runner.py" && target.name == "loop")
        .collect();
    assert!(
        namesakes.is_empty(),
        "aliased import must not resolve to unrelated loop: {namesakes:?}"
    );
}
