// codechi:test zut
use super::destructures::destructures;

fn binds(src: &str, name: &str) -> bool {
    destructures(src, name, src.len())
}

#[test]
fn declaration_and_parameter_patterns_bind() {
    // 4fdda779 callback-synthesizer.ts:2374-2378: excalidraw's `const { Sidebar, Footer } = excalidrawLib`,
    // `const [Panel] = useState(…)`, refine's `({ children, Header }) =>`, `({ icon: Icon }) =>`.
    assert!(binds("const { Sidebar, Footer } = excalidrawLib;", "Footer"));
    assert!(binds("const [Panel] = useState(null);", "Panel"));
    assert!(binds("function Layout({ children, Header }) {", "Header"));
    assert!(binds("({ icon: Icon }) => <Icon/>", "Icon"));
    assert!(binds("({ a: { Nested } }) => 1", "Nested"));
    assert!(binds("({ ...Rest }) => 1", "Rest"));
}

#[test]
fn renamed_keys_defaults_imports_and_control_heads_do_not_bind() {
    // 4fdda779 callback-synthesizer.ts:2379-2382, 2494-2495.
    assert!(!binds("({ footer: Footer }) => 1", "footer"));
    assert!(binds("({ Icon = DefaultIcon }) => 1", "Icon"));
    assert!(!binds("({ Icon = DefaultIcon }) => 1", "DefaultIcon"));
    assert!(!binds("const { Card } = require('./x');", "Card"));
    assert!(!binds("const { Card } = await import('./x');", "Card"));
    assert!(!binds("if ([a, Card].includes(x)) {", "Card"));
    assert!(!binds("x = { Card };", "Card"));
}

#[test]
fn only_names_before_the_end_count() {
    // 4fdda779 callback-synthesizer.ts:2386: `at < end`.
    let src = "const x = 1;\nconst { Card } = y;";
    assert!(!destructures(src, "Card", 12));
    assert!(destructures(src, "Card", src.len()));
}
