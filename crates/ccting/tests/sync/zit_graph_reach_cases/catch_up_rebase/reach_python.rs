use ::store::Store;

use super::answers::{assert_calls, node};
use super::run_case::run_case;
use crate::support::write;

#[test]
fn zit_python_external_write_to_module_global() {
    let invocation = std::cell::Cell::new(0);
    run_case(
        "zit_python_external_write_to_module_global",
        &[
            ("pkg/__init__.py", ""),
            ("pkg/settings.py", "conn = None\n\ndef go():\n    return conn.query()\n"),
            ("pkg/db.py", "class Database:\n    def query(self):\n        pass\n"),
            ("pkg/other.py", "class Other:\n    def query(self):\n        pass\n"),
            ("pkg/setup.py", "from pkg import settings\nfrom pkg.db import Database\n\ndef init():\n    settings.conn = Database()\n"),
            ("extra.py", "def extra():\n    pass\n"),
        ],
        &[("pkg/setup.py", "from pkg import settings\nfrom pkg.other import Other\n\ndef init():\n    settings.conn = Other()\n")],
        |root| write(root, "extra.py", "def extra():\n    return 1\n"),
        |root, _layer| {
            let go = node(root, "pkg/settings.py", "go", 3);
            let database = node(root, "pkg/db.py", "query", 2);
            let other = node(root, "pkg/other.py", "query", 2);
            println!("settings.go={} Database.query={} Other.query={}", go.id, database.id, other.id);
        },
        |root, layer| {
            let root_go = node(root, "pkg/settings.py", "go", 3);
            let database = node(root, "pkg/db.py", "query", 2);
            assert_calls(root, &root_go, &[(&database, 4)]);
            let layer_go = node(layer, "pkg/settings.py", "go", 3);
            let other = node(layer, "pkg/other.py", "query", 2);
            assert_calls(layer, &layer_go, &[(&other, 4)]);
            match invocation.get() {
                0 => println!("row 31 moved layer: settings.go -> Other.query"),
                1 => println!("row 31 independently fresh layer: settings.go -> Other.query"),
                _ => unreachable!(),
            }
            invocation.set(invocation.get() + 1);
        },
    );
}

#[test]
fn zit_inherited_method_moves_to_child() {
    let check = |root: &Store, layer: &Store| {
        let invoke = node(root, "use.py", "invoke", 3);
        let base = node(root, "classes.py", "run", 2);
        let child = node(layer, "classes.py", "run", 5);
        assert_ne!(base.id, child.id);
        assert_calls(root, &invoke, &[(&base, 4)]);
        assert_eq!(node(layer, "use.py", "invoke", 3).id, invoke.id);
        assert_calls(layer, &invoke, &[(&child, 4)]);
    };
    run_case(
        "zit_inherited_method_moves_to_child",
        &[
            ("classes.py", "class Base:\n    def run(self):\n        pass\n\nclass Child(Base):\n    pass\n"),
            ("use.py", "from classes import Child\n\ndef invoke():\n    Child().run()\n"),
            ("other.py", "def other():\n    pass\n"),
        ],
        &[("classes.py", "class Base:\n    pass\n\nclass Child(Base):\n    def run(self):\n        pass\n")],
        |root| write(root, "other.py", "def other():\n    return 1\n"),
        check,
        check,
    );
}

fn shifted_target(
    name: &str,
    initial: &[(&str, &str)],
    own: (&str, &str),
    updated_caller: &str,
    caller_line: u32,
    target: &str,
) {
    let check = |root: &Store, layer: &Store| {
        let caller = node(root, "caller.py", "caller", caller_line);
        let original = node(root, own.0, target, 1);
        let shifted = node(layer, own.0, target, 2);
        assert_ne!(original.id, shifted.id);
        assert_calls(root, &caller, &[(&original, caller_line + 1)]);
        assert_eq!(node(layer, "caller.py", "caller", caller_line).id, caller.id);
        assert_calls(layer, &caller, &[(&shifted, caller_line + 1)]);
    };
    run_case(
        name,
        initial,
        &[own],
        |root| write(root, "caller.py", updated_caller),
        check,
        |root, layer| {
            node(layer, "caller.py", "extra", caller_line + 3);
            check(root, layer);
        },
    );
}

#[test]
fn zit_python_init_reexport() {
    shifted_target(
        "zit_python_init_reexport",
        &[
            ("pkg/__init__.py", "from .impl import foo\n"),
            ("pkg/impl.py", "def foo():\n    pass\n"),
            ("caller.py", "from pkg import foo\ndef caller():\n    foo()\n"),
        ],
        ("pkg/impl.py", "\ndef foo():\n    pass\n"),
        "from pkg import foo\ndef caller():\n    foo()\n\ndef extra():\n    pass\n",
        2,
        "foo",
    );
}
