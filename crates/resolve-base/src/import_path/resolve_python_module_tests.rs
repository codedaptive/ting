// codechi:test zit
//! `resolve_python_module`: specifier shape, relative climbs and the order roots answer in.

use super::resolve_python_module::resolve_python_module;
use super::test_fixture::python_index as index;

#[test]
fn zut_specifier_shape_and_stdlib_heads() {
    // import-resolver.ts:877,1322-1327
    let i = index(&["pkg/main.py", "pkg/os.py", "os/path.py", "sys.py", "json.py", "re.py", "math.py", "datetime.py", "collections.py", "typing.py", "pathlib.py", "logging.py"], &[]);
    for bad in ["", "a/b", "a-b", "a b"] { assert_eq!(resolve_python_module(bad, "pkg/main.py", &i), None, "{bad}"); }
    // A slash path naming an indexed module (`pkg/main.py`) is still not a dotted module name.
    assert_eq!(resolve_python_module("pkg/main", "pkg/main.py", &i), None);
    for head in ["os", "sys", "json", "re", "math", "datetime", "collections", "typing", "pathlib", "logging"] { assert_eq!(resolve_python_module(head, "pkg/main.py", &i), None, "{head}"); }
    assert_eq!(resolve_python_module(".os", "pkg/main.py", &i).as_deref(), Some("pkg/os.py"));
}

#[test]
fn zut_relative_climb_boundaries_and_from_dot() {
    // import-resolver.ts:883-899
    let i = index(&["pkg/__init__.py", "pkg/sub/__init__.py", "pkg/sub/use.py", "pkg/peer.py", "root.py", "loose/use.py"], &[]);
    assert_eq!(resolve_python_module(".", "pkg/sub/use.py", &i).as_deref(), Some("pkg/sub/__init__.py"));
    assert_eq!(resolve_python_module("..peer", "pkg/sub/use.py", &i).as_deref(), Some("pkg/peer.py"));
    assert_eq!(resolve_python_module("...root", "pkg/sub/use.py", &i), None);
    assert_eq!(resolve_python_module("...root", "loose/use.py", &i), None);
    assert_eq!(resolve_python_module(".", "loose/use.py", &i), None);
}

#[test]
fn zut_nearest_containing_root_and_concrete_head_stop() {
    // import-resolver.ts:906-925
    let i = index(&["thing.py", "svc/thing.py", "svc/use.py", "svc/pkg/__init__.py", "other/pkg/__init__.py", "other/pkg/child.py"], &["svc/pyproject.toml", "other/pyproject.toml"]);
    assert_eq!(resolve_python_module("thing", "svc/use.py", &i).as_deref(), Some("svc/thing.py"));
    assert_eq!(resolve_python_module("pkg.child", "svc/use.py", &i), None);
}

#[test]
fn zut_one_or_multiple_external_concrete_roots() {
    // import-resolver.ts:930-936
    let one = index(&["app/use.py", "a/pkg/__init__.py", "a/pkg/m.py"], &["a/pyproject.toml"]);
    assert_eq!(resolve_python_module("pkg.m", "app/use.py", &one).as_deref(), Some("a/pkg/m.py"));
    let two = index(&["app/use.py", "a/pkg/__init__.py", "a/pkg/m.py", "b/pkg/__init__.py", "b/pkg/m.py"], &["a/pyproject.toml", "b/pyproject.toml"]);
    assert_eq!(resolve_python_module("pkg.m", "app/use.py", &two), None);
}

#[test]
fn zut_namespace_ambiguity() {
    // import-resolver.ts:938-944
    let i = index(&["app/use.py", "a/ns/m.py", "b/ns/m.py"], &["a/pyproject.toml", "b/pyproject.toml"]);
    assert_eq!(resolve_python_module("ns.m", "app/use.py", &i), None);
}
