// codechi:test rit
use super::spring_route_nodes::spring_route_nodes;
use crate::frameworks::FrameworkExtractionResult;
use ::shared::{EdgeKind, Language, ReferenceKind};
use std::collections::HashMap;

/// Routes of `src` with no comments (so the blanked text is the text itself) and no constants.
fn routes(file: &str, src: &str, lang: Language) -> FrameworkExtractionResult {
    spring_route_nodes(file, src, src, lang, &HashMap::new(), 0)
}

fn names(result: &FrameworkExtractionResult) -> Vec<&str> {
    result.nodes.iter().map(|n| n.name.as_str()).collect()
}

// Fork java.ts:247-320: every verb mapping first, then every method-level `@RequestMapping`.
#[test]
fn zut_verb_mappings_come_before_request_mappings() {
    let src = "class C {\n @RequestMapping(value = \"/b\", method = RequestMethod.POST)\n void b() {}\n @GetMapping(\"/a\")\n void a() {}\n @RequestMapping(\"/c\")\n void c() {}\n}";
    let result = routes("C.java", src, Language::Java);
    assert_eq!(names(&result), ["GET /a", "POST /b", "ANY /c"]);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["route:C.java:4:GET:/a", "route:C.java:2:POST:/b", "route:C.java:6:ANY:/c"]);
    assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
}

// Fork java.ts:273,299: a verb mapping on no method is still a route, with no reference; a `@RequestMapping`
// on no method is nothing.
#[test]
fn zut_mapping_on_a_field_routes_only_for_verb_mappings() {
    let src = "class C {\n @GetMapping(\"/x\")\n private String f;\n @RequestMapping(\"/y\")\n private String g;\n}";
    let result = routes("C.java", src, Language::Java);
    assert_eq!(names(&result), ["GET /x"]);
    assert!(result.references.is_empty());
}

// Fork java.ts:240-241,296: a class-level mapping behind other annotations and modifiers is the prefix, not a route.
#[test]
fn zut_class_level_mapping_behind_annotations_is_the_prefix() {
    let src = "@RequestMapping(\"/api\")\n@Validated\n@Tag(name = \"x\")\npublic final class C {\n @PatchMapping(\"/{id}\")\n public void p() {}\n @DeleteMapping\n public void d() {}\n}";
    let result = routes("C.java", src, Language::Java);
    assert_eq!(names(&result), ["PATCH /api/{id}", "DELETE /api"]);
    assert_eq!(result.nodes.iter().map(|n| n.qualified_name.as_str()).collect::<Vec<_>>(), ["C.java::route:/api/{id}", "C.java::route:/api"]);
}

// Fork java.ts:232-233,253: names in the mapping are read from the constants handed in.
#[test]
fn zut_constants_supply_paths() {
    let consts = HashMap::from([("P".to_string(), "/p".to_string())]);
    let result = spring_route_nodes("C.kt", "@PutMapping(P)\nfun put() = 1", "@PutMapping(P)\nfun put() = 1", Language::Kotlin, &consts, 0);
    assert_eq!(names(&result), ["PUT /p"]);
    let r = &result.references[0];
    assert_eq!((r.reference_name.as_str(), r.reference_kind, r.line, r.column, r.language), ("put", ReferenceKind::Edge(EdgeKind::References), 1, 0, Language::Kotlin));
    assert_eq!(result.nodes[0].language, Language::Kotlin);
}

// Fork java.ts:267: the width runs from `@` to past the arguments, in UTF-16 units of the source as written;
// the blanked text has one space per byte of the commented `é`.
#[test]
fn zut_width_is_measured_on_the_original_text() {
    let original = "@GetMapping( /* \u{e9} */ \"/x\")\nvoid x() {}";
    let safe = format!("@GetMapping({}\"/x\")\nvoid x() {{}}", " ".repeat(10));
    let result = spring_route_nodes("C.java", original, &safe, Language::Java, &HashMap::new(), 0);
    assert_eq!(result.nodes.iter().map(|n| (n.name.as_str(), n.start_column, n.end_column)).collect::<Vec<_>>(), [("GET /x", 0, 26)]);
}
