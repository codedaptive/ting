// codechi:test zut
//! `reference_name_tail`, pinned by the fork's sync-path-reference-retry, sync-route-module-retry, sync-import-retry
//! and sync-import-member-retry tests.

use super::reference_name_tail;

fn tail(name: &str, kind: &str) -> String {
    reference_name_tail(name, Some(kind))
}

#[test]
fn a_path_reference_is_parked_under_the_name_of_the_file_it_names() {
    assert_eq!(tail("snippets/price.liquid", "references"), "price.liquid");
    assert_eq!(tail("sections/404.liquid", "references"), "404.liquid");
    assert_eq!(
        tail("snippets/icon.logo.liquid", "references"),
        "icon.logo.liquid"
    );
}

#[test]
fn a_reference_that_names_no_file_keeps_its_symbol_tail() {
    assert_eq!(tail("Foo.Bar", "references"), "Bar");
    assert_eq!(tail("snippets/price", "references"), "snippets/price");
    assert_eq!(tail("lists::map/2", "references"), "map");
    // A call's slashes sit in its arguments, a comment or a division.
    assert_eq!(
        tail("assert.logfile(\"logs/error.log\").has.line", "calls"),
        "line"
    );
    assert_eq!(tail("(rss_kb / 1024.0).to_i", "calls"), "to_i");
}

#[test]
fn an_import_written_as_a_path_keeps_the_stem_of_its_path() {
    assert_eq!(tail("package:app/b.dart", "imports"), "b");
    assert_eq!(tail("./pages/Team", "imports"), "Team");
    assert_eq!(
        tail("import:./home.component#HomeComponent", "imports"),
        "home"
    );
    // No slash: the dotted tail, as the fork parks `c.h`.
    assert_eq!(tail("c.h", "imports"), "h");
    // An arity's slash reads as a path in an import; as a call, `lists::map/2` (`map`).
    assert_eq!(tail("lists::map/2", "imports"), "2");
    assert_eq!(tail("lists::map/2", "calls"), "map");
}

#[test]
fn a_route_module_reference_is_parked_under_its_module() {
    assert_eq!(
        tail("lazy-import:./pages/Team", "references"),
        "module:Team"
    );
    assert_eq!(
        tail("lazy-import:./routes/about.tsx", "references"),
        "module:about"
    );
    assert_eq!(
        tail("lazy-import:@/pages/Billing", "references"),
        "module:Billing"
    );
    assert_eq!(
        tail("lazy-import:./pages/Settings/", "references"),
        "module:Settings"
    );
    assert_eq!(
        tail("layout:lazy-import:./layouts/Shell", "references"),
        "module:Shell"
    );
    assert_eq!(tail("import:@/views/Login#Login", "calls"), "module:Login");
    assert_eq!(
        tail("import:../views/Home.vue#Home", "calls"),
        "module:Home"
    );
    assert_eq!(
        tail(
            "import:#/views/dashboard/analytics/index.vue#index",
            "calls"
        ),
        "module:index"
    );
    assert_eq!(
        tail("layout:import:@/layout/index.vue#index", "references"),
        "module:index"
    );
    assert_eq!(
        tail("import:./home/home.component#HomeComponent", "references"),
        "module:home"
    );
    assert_eq!(
        tail("import:./about/about.component#default", "references"),
        "module:about"
    );
    assert_eq!(
        tail(
            "layout:import:./admin/shell.component#ShellComponent",
            "references"
        ),
        "module:shell"
    );
}

#[test]
fn a_reference_that_names_no_module_keeps_its_tail() {
    assert_eq!(tail("layout:MainLayout", "references"), "MainLayout");
    assert!(!tail("lazy-import:..", "references").starts_with("module:"));
    assert_eq!(tail("import:./x", "calls"), "/x");
    // The same names as another kind of reference are not a route's.
    assert_eq!(tail("lazy-import:./pages/Team", "type_of"), "/pages/Team");
}

#[test]
fn a_member_call_is_parked_under_what_follows_its_last_dot() {
    // The names the fork's sync-import-member-retry test parks by member.
    let cases = [
        ("store.get", "get"),
        ("NODE_PATH_EXCLUDELIST.includes", "includes"),
        ("LogAPI.getVisitOverview().then", "then"),
        ("CONFIG.api.fetch", "fetch"),
        ("a.b.c.d", "d"),
        ("$el.$on", "$on"),
        ("helper", "helper"),
        ("café.größe", "größe"),
    ];
    for (name, expected) in cases {
        assert_eq!(tail(name, "calls"), expected, "{name}");
    }
}

#[test]
fn no_kind_reads_the_name_as_a_symbol() {
    assert_eq!(reference_name_tail("util.greet", None), "greet");
    assert_eq!(reference_name_tail("mod::fn", None), "fn");
    assert_eq!(reference_name_tail("snippets/price.liquid", None), "liquid");
}

#[test]
fn an_arity_is_cut_only_when_one_to_three_digits_end_the_name() {
    assert_eq!(tail("f/1", "calls"), "f");
    assert_eq!(tail("mod::fn/123", "calls"), "fn");
    assert_eq!(tail("x/1234", "calls"), "x/1234");
    // A name that is only an arity keeps itself.
    assert_eq!(tail("/1", "calls"), "/1");
}

#[test]
fn a_file_name_needs_ascii_word_characters_and_a_letter_extension() {
    assert_eq!(tail("a/x.component#Name", "references"), "component#Name");
    assert_eq!(tail("a/café.liquid", "references"), "liquid");
    assert_eq!(tail("a/b.1x", "references"), "1x");
}

#[test]
fn a_module_path_holds_no_javascript_line_terminator() {
    // The fork's pattern spells the path as `.+`, which stops at \n, \r, U+2028 and U+2029.
    for name in [
        "lazy-import:./a\nb",
        "import:./a\u{2028}b#B",
        "lazy-import:",
        "import:./a#",
    ] {
        assert!(!tail(name, "references").starts_with("module:"), "{name:?}");
    }
    // The export after the last `#` may hold one.
    assert_eq!(
        tail("import:./home/home.component#Home\nX", "references"),
        "module:home"
    );
}
