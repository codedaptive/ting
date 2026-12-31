// codechi:test zut
use super::render_module_path_text::render_module_path_text;
use serde_json::json;

#[test]
fn zut_render_module_path_text() {
    let rows = [
        (
            json!({"file": "src/a.rs", "hash": "h1", "language": "rust", "module_path": "crate::a",
                   "crate": "xiu_example", "parent": "src/lib.rs",
                   "indexState": [{"folder": "/r", "revision": "r1", "writes": 2}]}),
            "src/a.rs\nhash h1\nlanguage rust\nmodule_path crate::a\ncrate xiu_example\nparent src/lib.rs\nIndex: r1 write 2\n",
        ),
        (
            json!({"file": "src/b.rs", "hash": null, "language": "rust", "module_path": "crate::b",
                   "crate": null, "parent": null}),
            "src/b.rs\nhash none\nlanguage rust\nmodule_path crate::b\ncrate none\nparent none\n",
        ),
        (
            json!({"file": "x/c.rs", "hash": "h3", "language": "rust", "module_path": null,
                   "not_found": "x/c.rs has no rust module path: no mod declaration reaches it from a crate root."}),
            "x/c.rs\nhash h3\nlanguage rust\nmodule_path none\n\
x/c.rs has no rust module path: no mod declaration reaches it from a crate root.\n",
        ),
        (
            json!({"file": "../out.rs", "module_path": null, "not_found": "\"../out.rs\" is outside the project root /r."}),
            "../out.rs\nhash none\nmodule_path none\n\"../out.rs\" is outside the project root /r.\n",
        ),
        (json!({"unsupported": "not supported for go yet"}), "not supported for go yet\n"),
    ];
    for (answer, want) in rows {
        assert_eq!(render_module_path_text(&answer), want, "{answer}");
    }
}
