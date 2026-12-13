//! Real index/extract/resolve/Store outcomes for Spring and Astro; no corpus measurement.

pub(crate) mod astro;
pub(crate) mod detection;
pub(crate) mod spring;

// Reuse the actual cold-index fixture without editing or reformatting it.
use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, Node};
use fixture::Indexed;

const GRADLE: &str = "plugins { id 'org.springframework.boot' version '3.2.0' }\n";
const CONTROLLER_FILE: &str = "src/main/java/demo/OwnerController.java";
const CONTROLLER: &str = "package demo;\n@RestController\n@RequestMapping(\"/owners\")\npublic class OwnerController {\n    @GetMapping(\"/{id}\")\n    public String show() { return \"owner\"; }\n}\n";
const CONFIG_FILE: &str = "src/main/resources/application.properties";
const CONFIG: &str = "spring.datasource.url=jdbc:secret\n";
const VALUE_FILE: &str = "src/main/java/demo/DatabaseConfig.java";
const VALUE_SOURCE: &str = "package demo;\npublic class DatabaseConfig {\n    @Value(\"${spring.datasource.url}\")\n    private String url;\n}\n";
const ASTRO_FILES: &[(&str, &str)] = &[
    ("package.json", r#"{"dependencies":{"astro":"4.0.0"}}"#),
    (
        "src/pages/index.astro",
        "---\nconst title = 'Home';\n---\n<h1>{title}</h1>\n",
    ),
    (
        "src/pages/blog/[slug].astro",
        "---\nconst title = 'Post';\n---\n<article>{title}</article>\n",
    ),
    (
        "src/pages/api/posts.ts",
        "export async function GET() { return new Response('posts'); }\n",
    ),
    ("src/pages/_draft.astro", "<h1>Unpublished</h1>\n"),
];

/// Require the persisted edge to land on the independently selected symbol with the contract's confidence.
fn assert_framework_edge(
    index: &Indexed,
    source: &Node,
    target: &Node,
    kind: EdgeKind,
    framework: &str,
    confidence: f64,
) {
    let edges = index.store.edges_out(&source.id, &[kind]).unwrap();
    assert_eq!(
        edges.len(),
        1,
        "one {kind:?} edge from {}: {edges:?}",
        source.id
    );
    assert_eq!(edges[0].target, target.id, "{edges:?}");
    let metadata = edges[0].metadata.as_ref().expect("resolution metadata");
    assert_eq!(
        metadata.get("resolvedBy").and_then(|v| v.as_str()),
        Some("framework")
    );
    assert_eq!(
        metadata.get("framework").and_then(|v| v.as_str()),
        Some(framework)
    );
    assert_eq!(
        metadata.get("confidence").and_then(|v| v.as_f64()),
        Some(confidence)
    );
}
