// codechi:test zut
use super::is_template_view_file;

#[test]
fn zut_is_template_view_file_matches_the_fork_view_extensions() {
    let cases = [
        ("Views/Home/Index.cshtml", true),
        ("Pages/Counter.razor", true),
        ("src/App.vue", true),
        ("src/App.Vue", true),
        ("src/lib/Card.svelte", true),
        ("src/pages/index.astro", true),
        ("src/app.ts", false),
        ("src/app.js", false),
        ("src/views.rs", false),
        ("src/vue", false),
        ("src/App.vue.bak", false),
    ];
    let mut failures = Vec::new();
    for (path, expected) in cases {
        let actual = is_template_view_file(path);
        if actual != expected {
            failures.push(format!("{path:?}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
