// codechi:test rit
use super::super::vb_test_support::{reference, vb};
use super::break_vb_tie;
use ::resolve_base::context::MemoryContext;
use ::shared::{Node, NodeKind};

fn run(id: &str, qn: &str, file: &str) -> Node {
    vb(id, NodeKind::Method, "Run", qn, file, 1, 1)
}

// Fork vbnet-receivers.ts:948-988, with no project root (so no file is in a project): one qualified name (case aside)
// is one guess; else the caller's own file; else the most leading directories shared with the caller; else none. Each
// row: the calling file, the tied guesses, the pick.
#[test]
fn zut_break_vb_tie() {
    let ctx = MemoryContext::default();
    let rows: [(&str, Vec<Node>, Option<&str>); 6] = [
        ("app/ui/Form.vb", vec![run("a1", "App::Color::Run", "x/A.vb"), run("a2", "app::color::run", "y/B.vb")], Some("a1")),
        ("app/ui/Form.vb", vec![run("b", "B::Run", "app/ui/B.vb"), run("own", "Form::Run", "app/ui/Form.vb")], Some("own")),
        ("app/ui/Form.vb", vec![run("far", "Lib::C::Run", "lib/C.vb"), run("near", "Core::C::Run", "app/core/C.vb")], Some("near")),
        ("app/ui/Form.vb", vec![run("p", "P::Run", "app/x/P.vb"), run("q", "Q::Run", "app/y/Q.vb")], None),
        ("app/ui/Form.vb", vec![run("f1", "F1::Run", "app/ui/Form.vb"), run("f2", "F2::Run", "app/ui/Form.vb")], None),
        ("Form.vb", vec![run("root", "B::Run", "B.vb"), run("sub", "C::Run", "x/C.vb")], None),
    ];
    for (file, tied, want) in rows {
        let got = break_vb_tie(tied, &reference("caller", "Run", file, 1), &ctx);
        assert_eq!(got.map(|n| n.id).as_deref(), want, "{file} {want:?}");
    }
}
