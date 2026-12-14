use reference_data::{import_path_keys, member_tail, module_reference_keys, module_tail, reference_name_tail};
#[test]
fn reference_kind_distinguishes_file_names_arities_and_route_modules() {
    for (name, kind, expected) in [
        ("snippets/icon.logo.liquid", "references", "icon.logo.liquid"),
        ("lists::map/2", "calls", "map"),
        ("lists::map/2", "imports", "2"),
        ("import:./home.component#HomeComponent", "imports", "home"),
        ("layout:lazy-import:./layouts/Shell", "references", "module:Shell"),
        ("import:#/views/dashboard/analytics/index.vue#index", "calls", "module:index"),
        ("assert.logfile(\"logs/error.log\").has.line", "calls", "line"),
        ("c.h", "imports", "h"),
    ] {
        assert_eq!(reference_name_tail(name, Some(kind)), expected, "{name} ({kind})");
    }
}

#[test]
fn member_retry_uses_the_last_dot_even_when_the_tail_is_empty() {
    for (name, expected) in [("café.größe", "größe"), ("helper", "helper"), ("a.", "")] {
        assert_eq!(member_tail(name), expected);
    }
}

#[test]
fn import_retry_preserves_raw_segments_and_deduplicates_in_insertion_order() {
    assert_eq!(import_path_keys("pkg.v2/types.d.ts"), ["pkg.v2", "pkg", "types.d.ts", "types"]);
    assert_eq!(import_path_keys("foo/foo.ts"), ["foo", "foo.ts"]);
    assert_eq!(import_path_keys("a//b.ts"), ["", "b.ts", "b"]);
    assert_eq!(import_path_keys(r"src\b.ts"), [r"src\b.ts", r"src\b"]);
}

#[test]
fn module_retry_includes_the_grandparent_only_for_python_initializers() {
    assert_eq!(
        module_reference_keys("app/pkg/sub/__init__.py"),
        ["module:sub", "module:__init__.py", "module:__init__", "module:pkg"]
    );
    assert_eq!(module_reference_keys("app/pkg/sub/index.ts"), ["module:sub", "module:index.ts", "module:index"]);
    assert_eq!(module_tail("./"), "");
    assert_eq!(module_tail("@/views/error/404.vue"), "module:404");
}
