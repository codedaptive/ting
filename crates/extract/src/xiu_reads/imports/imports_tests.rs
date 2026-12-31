// codechi:test zit
//! Tests for `imports`.

use super::{ImportStatement, ImportsAnswer};
use crate::xiu_reads::imports;
use ::shared::Language;

fn statement(line: u32, text: &str, from: Option<&str>, names: &[&str]) -> ImportStatement {
    ImportStatement {
        line,
        text: text.to_owned(),
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        from: from.map(str::to_owned),
    }
}

#[test]
fn imports_reports_statements_as_written() {
    use ImportsAnswer::{Imports, Unsupported};
    use Language::{Go, Python, Rust};

    let rows = [
        (
            "rust nested groups",
            Rust,
            "use a::{b::C, d::{E, F as G}, self};",
            Imports(vec![statement(1, "use a::{b::C, d::{E, F as G}, self};", Some("a"), &["b::C", "d::E", "d::F as G", "self"])]),
        ),
        ("rust bare", Rust, "use regex;", Imports(vec![statement(1, "use regex;", Some(""), &["regex"])])),
        (
            "rust path",
            Rust,
            "use std::collections::HashMap;",
            Imports(vec![statement(1, "use std::collections::HashMap;", Some("std::collections"), &["HashMap"])]),
        ),
        ("rust glob", Rust, "use a::b::*;", Imports(vec![statement(1, "use a::b::*;", Some("a::b"), &["*"])])),
        ("rust public alias", Rust, "pub use crate::x as y;", Imports(vec![statement(1, "pub use crate::x as y;", Some("crate"), &["x as y"])])),
        ("rust extern", Rust, "extern crate foo;", Imports(vec![statement(1, "extern crate foo;", Some(""), &["foo"])])),
        ("rust extern alias", Rust, "extern crate foo as bar;", Imports(vec![statement(1, "extern crate foo as bar;", Some(""), &["foo as bar"])])),
        (
            "rust multiline",
            Rust,
            "use a::{\n    b,\n    c as   d,\n};",
            Imports(vec![statement(1, "use a::{\n    b,\n    c as   d,\n};", Some("a"), &["b", "c as d"])]),
        ),
        ("rust root group", Rust, "use {a, b::c};", Imports(vec![statement(1, "use {a, b::c};", Some(""), &["a", "b::c"])])),
        (
            "rust depth and order",
            Rust,
            "use first;\nfn f() {\n    use inner::Item;\n}\nmod m {\n    use nested::Other;\n}\nuse last;\n",
            Imports(vec![
                statement(1, "use first;", Some(""), &["first"]),
                statement(3, "use inner::Item;", Some("inner"), &["Item"]),
                statement(6, "use nested::Other;", Some("nested"), &["Other"]),
                statement(8, "use last;", Some(""), &["last"]),
            ]),
        ),
        (
            "rust attribute and visibility",
            Rust,
            "#[cfg(test)]\npub(crate) use crate::x;\n",
            Imports(vec![statement(2, "pub(crate) use crate::x;", Some("crate"), &["x"])]),
        ),
        ("rust path whitespace", Rust, "use a :: b :: C;", Imports(vec![statement(1, "use a :: b :: C;", Some("a::b"), &["C"])])),
        ("rust no imports", Rust, "fn f() {}\n", Imports(vec![])),
        (
            "python from alias",
            Python,
            "from x import a, b as c",
            Imports(vec![statement(1, "from x import a, b as c", Some("x"), &["a", "b as c"])]),
        ),
        ("python relative package", Python, "from ..pkg import a", Imports(vec![statement(1, "from ..pkg import a", Some("..pkg"), &["a"])])),
        ("python relative dot", Python, "from . import a", Imports(vec![statement(1, "from . import a", Some("."), &["a"])])),
        ("python import", Python, "import a.b, c as d", Imports(vec![statement(1, "import a.b, c as d", None, &["a.b", "c as d"])])),
        ("python glob", Python, "from x import *", Imports(vec![statement(1, "from x import *", Some("x"), &["*"])])),
        (
            "python multiline",
            Python,
            "from x import (\n    a,\n    b,\n)",
            Imports(vec![statement(1, "from x import (\n    a,\n    b,\n)", Some("x"), &["a", "b"])]),
        ),
        ("python future", Python, "from __future__ import annotations", Imports(vec![statement(1, "from __future__ import annotations", Some("__future__"), &["annotations"])])),
        (
            "python depth and order",
            Python,
            "import first\ndef f():\n    import inner\n    if True:\n        from x import inside\n    try:\n        import tried\n    except Exception:\n        pass\nimport last\n",
            Imports(vec![
                statement(1, "import first", None, &["first"]),
                statement(3, "import inner", None, &["inner"]),
                statement(5, "from x import inside", Some("x"), &["inside"]),
                statement(7, "import tried", None, &["tried"]),
                statement(10, "import last", None, &["last"]),
            ]),
        ),
        ("python alias whitespace", Python, "from x import a as   b", Imports(vec![statement(1, "from x import a as   b", Some("x"), &["a as b"])])),
        ("python no imports", Python, "def f():\n    pass\n", Imports(vec![])),
        ("unsupported language", Go, "import \"fmt\"", Unsupported),
    ];
    let mut failed = Vec::new();
    for (name, language, content, expected) in &rows {
        match std::panic::catch_unwind(|| imports(content, *language)) {
            Ok(actual) if actual == *expected => {}
            Ok(actual) => failed.push(format!("{name}: expected {expected:?}, got {actual:?}")),
            Err(_) => failed.push(format!("{name}: panicked")),
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
