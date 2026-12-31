// codechi:test rit
//! `collect_test_requests` (4fdda779 tier-synthesizer.ts:1119-1177).

use std::collections::HashMap;

use super::collect_test_requests;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const JAVA: &str = "src/test/java/demo/OwnerTests.java";
const JAVA_SOURCE: &str = r#"import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.*;
class OwnerTests {
    void show() {
        mockMvc.perform(get("/owners/{id}", 1)); // get("/commented")
        mockMvc.perform(get(url));
    }
}
"#;
const KOTLIN: &str = "src/test/kotlin/demo/ApiTest.kt";
const KOTLIN_SOURCE: &str = "fun t() { /* \u{e9} */ mockMvc.get(\"/x/$id\") }\n";
const BARE: &str = "src/test/java/demo/BareTest.java";
const BARE_SOURCE: &str = "class BareTest { void a() { mockMvc.perform(get(\"/x\")); } }\n";

#[test]
fn zut_collect_test_requests_reads_sites_from_their_enclosing_node() {
    let mut ctx = MemoryContext::default();
    for (path, source) in [
        (JAVA, JAVA_SOURCE),
        (KOTLIN, KOTLIN_SOURCE),
        (BARE, BARE_SOURCE),
    ] {
        ctx.add_file(path, source);
    }
    let mut show = node(
        "show",
        NodeKind::Method,
        "show",
        "OwnerTests::show",
        JAVA,
        Language::Java,
        3,
    );
    show.end_line = 6;
    ctx.add_node(show);
    ctx.add_node(node(
        "kt",
        NodeKind::File,
        "ApiTest.kt",
        KOTLIN,
        KOTLIN,
        Language::Kotlin,
        1,
    ));
    for (file, expected) in [
        // Column 24: eight spaces and `mockMvc.perform(`; the commented call and the non-literal `url` give no site.
        (
            JAVA,
            vec![(
                "show",
                4,
                24,
                "get",
                "GET",
                vec!["owners", "*"],
                "/owners/${…}",
            )],
        ),
        // Column 18 counts `é` as one UTF-16 unit; with no enclosing function the file node is the source.
        (
            KOTLIN,
            vec![("kt", 1, 18, "mockMvc.get", "GET", vec!["x", "*"], "/x/${…}")],
        ),
        // No MockMvcRequestBuilders: the bare `get(` is not read.
        (BARE, vec![]),
    ] {
        let sites: Vec<_> = collect_test_requests(&ctx, file, &mut HashMap::new())
            .into_iter()
            .map(|s| {
                (
                    s.from.id, s.line, s.column, s.callee, s.method, s.segs, s.display,
                )
            })
            .collect();
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(from, line, column, callee, method, segs, display)| {
                let segs: Vec<String> = segs.into_iter().map(String::from).collect();
                (
                    from.to_string(),
                    line,
                    column,
                    callee.to_string(),
                    method.to_string(),
                    segs,
                    display.to_string(),
                )
            })
            .collect();
        assert_eq!(sites, expected, "{file}");
    }
}
