// codechi:test zut
use super::parse_vue_routes::parse_vue_routes;

// Fork __tests__/vue-router.test.ts:27-85; vue-router.ts:135-195.
const ROUTES: &str = r#"import { createRouter } from 'vue-router'
const routes = [
  { name: 'home', path: '/', component: () => import('@/views/Home') },
  { name: 'login', path: '/login', component: () => import('@/views/Login') },
  { name: 'settings', path: '/settings', component: () => import('@/views/Settings'), meta: { requiresAuth: true } },
  { name: 'profile', path: '/profile/:username', component: Profile,
    children: [{ path: 'favorites', component: Favorites }] }
]
"#;

#[test]
fn zut_each_route_keeps_its_own_name_and_path() {
    let entries = parse_vue_routes(ROUTES, "src/router/index.ts");
    let pairs: Vec<_> = entries.iter().map(|e| (e.name.as_deref(), e.path.as_str())).collect();
    assert_eq!(pairs, [(Some("home"), "/"), (Some("login"), "/login"), (Some("settings"), "/settings"), (None, "/profile/:username/favorites"), (Some("profile"), "/profile/:username")]);
}

#[test]
fn zut_lazy_import_tail_and_identifier_are_components() {
    let entries = parse_vue_routes(ROUTES, "src/router/index.ts");
    let names: Vec<_> = entries.iter().map(|e| e.component.as_deref()).collect();
    assert_eq!(names, [Some("Home"), Some("Login"), Some("Settings"), Some("Favorites"), Some("Profile")]);
    assert_eq!(entries[0].spec.as_deref(), Some("@/views/Home"));
    assert_eq!(entries[4].spec, None);
}

#[test]
fn zut_child_inherits_parent_as_layout() {
    let entries = parse_vue_routes(ROUTES, "src/router/index.ts");
    let child = &entries[3];
    assert_eq!(child.layouts.len(), 1);
    assert_eq!(child.layouts[0].component, "Profile");
    assert_eq!(child.layouts[0].spec, None);
}

#[test]
fn zut_unrelated_files_without_router_gate_have_no_routes() {
    assert!(parse_vue_routes("export const paths = [{ path: '/x', component: X }]", "src/app.ts").is_empty());
    assert!(parse_vue_routes("const x = 1", "src/app.ts").is_empty());
}

#[test]
fn zut_router_gates_admit_named_route_tables() {
    let table = "const tableRoutes = [{ path: '/x', component: X }]";
    for (content, file) in [
        (format!("createRouter(); {table}"), "src/app.ts"),
        (format!("import {{ Router }} from 'vue-router'; {table}"), "src/app.ts"),
        (table.to_string(), "src/router/index.ts"),
        ("const routes = [{ path: '/x', component: X }]".to_string(), "src/app.ts"),
    ] {
        let entries = parse_vue_routes(&content, file);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "/x");
    }
}

#[test]
fn zut_redirecting_layout_and_wildcard_do_not_emit_routes() {
    let source = "const routes = [\n{ path: '/admin', component: Layout, redirect: '/admin/users', children: [\n{path: 'users', component: Users}\n]},\n{path: '*', component: Home}\n]";
    let entries = parse_vue_routes(source, "src/router/index.ts");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path, "/admin/users");
    assert_eq!(entries[0].layouts[0].component, "Layout");
    assert_eq!(entries[0].line, 3);
}

#[test]
fn zut_line_number_belongs_to_the_path_field() {
    let source = "const routes = [\n{ name: 'home',\n  path: '/',\n  component: Home }\n]";
    let entries = parse_vue_routes(source, "src/router/index.ts");
    assert_eq!(entries[0].line, 3);
}

const COMMENT_GATE: &str = "// import { createRouter } from 'vue-router'\nconst appRoutes = [{ path: '/x', component: X }]";

// Fork vue-router.ts:136-138 applies the gate before blanking comments.
#[test]
fn zut_fork_bug_commented_import_opens_router_gate() {
    let entries = parse_vue_routes(COMMENT_GATE, "src/app.ts");
    assert_eq!(entries.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["/x"]);
}

/// The correct answer for the fork bug above: a commented import does not admit a table.
#[test]
#[ignore = "fork bug (commented import opens router gate, vue-router.ts:136-138 at 4fdda779): correct answer"]
fn zut_correct_commented_import_does_not_open_router_gate() {
    assert!(parse_vue_routes(COMMENT_GATE, "src/app.ts").is_empty());
}

const STRING_TABLE: &str = "const example = \"const routes = [{path:'/fake', component: Fake}]\"";

// Fork vue-router.ts:138,184-194 searches table openers inside strings.
#[test]
fn zut_fork_bug_route_table_inside_string_is_read() {
    let entries = parse_vue_routes(STRING_TABLE, "src/router/index.ts");
    assert_eq!(entries.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["/fake"]);
}

/// The correct answer for the fork bug above: a string is not a route table.
#[test]
#[ignore = "fork bug (table opener inside string is parsed, vue-router.ts:138,184-194 at 4fdda779): correct answer"]
fn zut_correct_string_does_not_declare_a_route() {
    assert!(parse_vue_routes(STRING_TABLE, "src/router/index.ts").is_empty());
}
