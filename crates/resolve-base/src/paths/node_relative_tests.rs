// codechi:test zut
//! `node_relative` against Node's documented `path.relative`, with component lists built by hand so the Windows rows
//! run on any host.

use std::ffi::OsString;

use crate::paths::node_relative;

fn parts(texts: &[&str]) -> Vec<OsString> {
    texts.iter().map(OsString::from).collect()
}

#[test]
fn zut_node_relative() {
    let cases: [(&[&str], &[&str], bool, &str); 10] = [
        (&["/", "a", "b"], &["/", "a", "b", "cfg", "t.json"], false, "cfg/t.json"),
        (&["/", "a", "b"], &["/", "x", "c.json"], false, "../../x/c.json"),
        (&["/", "a", "b"], &["/", "a", "b"], false, ""),
        (&["/", "a", "b"], &["/", "a", "bc", "x.json"], false, "../bc/x.json"),
        (&["/"], &["/", "x.json"], false, "x.json"),
        (&["/", "Proj"], &["/", "proj", "x"], false, "../proj/x"),
        (&["c:", "\\", "proj"], &["C:", "\\", "Proj", "Src"], true, "Src"),
        (&["C:", "\\", "Proj", "Build"], &["c:", "\\", "proj", "Inc"], true, "../Inc"),
        (&["C:", "\\", "proj"], &["D:", "\\", "inc", "a"], true, "D:/inc/a"),
        (&["C:", "\\", "p"], &["\\\\srv\\share", "\\", "a"], true, "//srv/share/a"),
    ];
    let mut failures = Vec::new();
    for (from, to, windows, expected) in cases {
        let actual = node_relative(&parts(from), &parts(to), windows);
        if actual != expected {
            failures.push(format!("from={from:?} to={to:?} windows={windows}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
