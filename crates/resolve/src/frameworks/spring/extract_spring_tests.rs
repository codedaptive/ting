// codechi:test rit
use super::extract_spring::extract_spring;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn zut_every_node_carries_the_given_time() {
    let src = "@RequestMapping(\"/base\")\npublic class UserController {\n  @GetMapping({\"/x\", \"/y\"})\n  public String handle() { return \"ok\"; }\n}";
    let result = extract_spring("UserController.java", src, 1_234_567);
    assert_eq!(result.nodes.len(), 2);
    for node in result.nodes {
        assert_eq!(node.updated_at, 1_234_567);
    }
}

#[test]
fn zut_value_and_configuration_properties_nodes_carry_the_given_time() {
    let src = "@ConfigurationProperties(\"app\")\n@RequestMapping(\"/base\")\npublic class UserController {\n  @Value(\"${db.url}\") String url;\n  @GetMapping(\"/x\")\n  public String handle() { return \"ok\"; }\n}";
    let result = extract_spring("UserController.java", src, 1_234_567);
    let ids: Vec<&str> = result.nodes.iter().map(|n| n.id.as_str()).collect();
    assert!(ids.contains(&"spring-value:UserController.java:4:db.url"), "{ids:?}");
    assert!(ids.contains(&"spring-cp:UserController.java:1:app"), "{ids:?}");
    for node in &result.nodes {
        assert_eq!(node.updated_at, 1_234_567, "{}", node.id);
    }
}

// Fork frameworks.test.ts:1080-1094.
#[test]
fn zut_unresolved_class_or_method_paths_emit_no_route() {
    for (base, mapping) in [("External.MISSING", "@GetMapping"), ("value = MISSING, produces = \"application/json\"", "@GetMapping(\"/ok\")"), ("\"/base\"", "@GetMapping(External.MISSING)"), ("\"/base\"", "@GetMapping(path = MISSING, produces = \"application/json\")"), ("\"/base\"", "@RequestMapping(value = MISSING, method = RequestMethod.GET)")] {
        let src = format!("@RequestMapping({base})\npublic class UserController {{\n  // public static final String MISSING = \"/comment\";\n  {mapping}\n  public String handle() {{ return \"ok\"; }}\n}}");
        let result = extract_spring("UserController.java", &src, 0);
        assert!(result.nodes.is_empty());
        assert!(result.references.is_empty());
    }
}

// Fork java.ts:214-230.
#[test]
fn zut_other_file_types_are_not_scanned_for_java_annotations() {
    let result = extract_spring("Controller.scala", "@GetMapping(\"/x\") public String handler() {} ", 0);
    assert!(result.nodes.is_empty());
    assert!(result.references.is_empty());
}

// Fork frameworks.test.ts:1019-1035.
#[test]
fn zut_java_and_kotlin_path_arrays_form_cartesian_product() {
    for (file, base, mapping, handler) in [
        ("UserController.java", "{\"/a\", \"/b\"}", "@GetMapping({\"/x\", \"/y\"})", "public String handle() { return \"ok\"; }"),
        ("UserController.java", "path = {\"/a\", \"/b\"}", "@RequestMapping(value = {\"/x\", \"/y\"}, method = RequestMethod.GET)", "public String handle() { return \"ok\"; }"),
        ("UserController.kt", "value = [\"/a\", \"/b\"]", "@GetMapping(path = [\"/x\", \"/y\"])", "fun handle(): String = \"ok\""),
    ] {
        let src = format!("@RestController\n@RequestMapping({base})\npublic class UserController {{\n  {mapping}\n  {handler}\n}}");
        let result = extract_spring(file, &src, 0);
        assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["GET /a/x", "GET /a/y", "GET /b/x", "GET /b/y"]);
        assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["handle", "handle", "handle", "handle"]);
        assert_eq!(result.references.iter().map(|r| r.from_node_id.as_str()).collect::<Vec<_>>(), result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>());
    }
}

// Fork frameworks.test.ts:1037-1049.
#[test]
fn zut_same_file_constants_supply_class_prefix() {
    for args in ["ErrorHandler.PATH", "PATH", "value = ErrorHandler.PATH", "path = PATH"] {
        let src = format!("@Controller\n@RequestMapping({args})\npublic class ErrorHandler {{\n  public static final String PATH = \"/error\";\n  @RequestMapping(method = {{RequestMethod.GET}})\n  public String handle() {{ return \"err\"; }}\n}}");
        let result = extract_spring("ErrorHandler.java", &src, 0);
        assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["GET /error"]);
        assert_eq!(result.references[0].reference_name, "handle");
    }
}

// Fork frameworks.test.ts:1052-1064.
#[test]
fn zut_literal_and_constant_paths_ignore_unresolved_array_entries() {
    let src = "@RequestMapping({\"/api\", \"/{tenant}/api\"})\npublic class ItemController {\n  public static final String ITEMS = \"/items\";\n  @GetMapping(path = {ITEMS, \"/items/{id}\", External.MISSING}, produces = \"application/json\")\n  public String get() { return \"ok\"; }\n}";
    let result = extract_spring("ItemController.java", src, 0);
    assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["GET /api/items", "GET /api/items/{id}", "GET /{tenant}/api/items", "GET /{tenant}/api/items/{id}"]);
    assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["get", "get", "get", "get"]);
}

// Fork frameworks.test.ts:1066-1078.
#[test]
fn zut_non_path_attributes_do_not_become_paths() {
    for (args, name) in [("value = \"/ok\", produces = \"application/json\"", "GET /base/ok"), ("consumes = {\"application/json\", \"text/plain\"}, path = \"/ok\", produces = \"application/json\"", "GET /base/ok"), ("produces = \"application/json\", consumes = \"text/plain\"", "GET /base")] {
        let src = format!("@RequestMapping(\"/base\")\npublic class UserController {{\n  @GetMapping({args})\n  public String handle() {{ return \"ok\"; }}\n}}");
        let result = extract_spring("UserController.java", &src, 0);
        assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), [name]);
    }
}

// Fork frameworks.test.ts:1096-1111.
#[test]
fn zut_bare_mappings_inherit_class_prefix_without_class_route() {
    for (mapping, name) in [("@GetMapping", "GET /base"), ("@GetMapping()", "GET /base"), ("@RequestMapping(method = RequestMethod.GET)", "GET /base"), ("@RequestMapping(method = {RequestMethod.GET})", "GET /base"), ("@RequestMapping", "ANY /base")] {
        let src = format!("@RequestMapping(\"/base\")\npublic class UserController {{\n  {mapping}\n  public String handle() {{ return \"ok\"; }}\n}}");
        let result = extract_spring("UserController.java", &src, 0);
        assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), [name]);
        assert_eq!(result.references[0].reference_name, "handle");
    }
}

// Fork frameworks.test.ts:1113-1130,2222-2236.
#[test]
fn zut_comments_do_not_create_routes_or_shift_annotation_lines() {
    let src = "/**\n * Controller documentation.\n */\n@RequestMapping(\"/base\")\npublic class UserController {\n  /**\n   * Handler documentation with @GetMapping(\"/fake\").\n   */\n  @GetMapping({\"/x\", \"/y\"})\n  public String handle() { return \"ok\"; }\n}";
    let result = extract_spring("UserController.java", src, 0);
    assert_eq!(result.nodes.iter().map(|n| (n.name.as_str(), n.start_line, n.end_line)).collect::<Vec<_>>(), [("GET /base/x", 9, 9), ("GET /base/y", 9, 9)]);
    assert_eq!(result.references.iter().map(|r| (r.reference_name.as_str(), r.line)).collect::<Vec<_>>(), [("handle", 9), ("handle", 9)]);
}

// Fork frameworks.test.ts:1132-1155; java.ts:258-283.
#[test]
fn zut_route_and_handler_reference_preserve_source_identity() {
    let result = extract_spring("VetController.kt", "\n@GetMapping(\"/vets\")\nfun showVetList(model: MutableMap<String, Any>): String {\n  return \"vets\"\n}\n", 0);
    assert_eq!(result.nodes.len(), 1);
    let n = &result.nodes[0];
    assert_eq!(n.id, "route:VetController.kt:2:GET:/vets");
    assert_eq!(n.name, "GET /vets");
    assert_eq!(n.qualified_name, "VetController.kt::route:/vets");
    assert_eq!((n.kind, n.language, n.start_line, n.end_line, n.start_column, n.end_column), (NodeKind::Route, Language::Kotlin, 2, 2, 0, 20));
    assert_eq!(result.references.len(), 1);
    let r = &result.references[0];
    assert_eq!(r.from_node_id, "route:VetController.kt:2:GET:/vets");
    assert_eq!(r.reference_name, "showVetList");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
    assert_eq!((r.line, r.column, r.language), (2, 0, Language::Kotlin));
}

// Fork frameworks.test.ts:1174-1202.
#[test]
fn zut_package_private_handlers_bind_to_their_own_routes() {
    let src = "@RestController\n@RequestMapping(\"/api/articles\")\nclass ArticleController {\n @GetMapping\n List<String> list() { return null; }\n @GetMapping(\"/{slug}\")\n String get(String slug) { return slug; }\n @PostMapping\n void create(String body) {}\n @DeleteMapping(\"/{slug}\")\n public void delete(String slug) {}\n @RequestMapping(value = \"/feed\", method = RequestMethod.GET)\n ResponseEntity<String> feed() { return null; }\n}";
    let result = extract_spring("ArticleController.java", src, 0);
    assert_eq!(result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["GET /api/articles", "GET /api/articles/{slug}", "POST /api/articles", "DELETE /api/articles/{slug}", "GET /api/articles/feed"]);
    assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["list", "get", "create", "delete", "feed"]);
}

// Fork frameworks.test.ts:1204-1245.
#[test]
fn zut_generic_and_stacked_java_and_kotlin_handlers_are_read() {
    for (file, declaration, expected) in [
        ("ItemController.java", "List<String> generic()", "generic"),
        ("ItemController.java", "static <T extends Comparable<T>> java.util.Map<String, java.util.List<T>>[] typeParams()", "typeParams"),
        ("ItemController.java", "@Operation(summary = \"List (all) items\", tags = {\"a)\"})\n @ApiResponses({ @ApiResponse(responseCode = \"200\"), @ApiResponse(responseCode = \"404\") })\n List<Item> stacked()", "stacked"),
        ("ItemController.kt", "internal suspend fun modified(): String", "modified"),
        ("ItemController.kt", "fun <T> generic(): List<T>", "generic"),
        ("ItemController.kt", "@ResponseBody\n override fun stacked(): String", "stacked"),
    ] {
        let src = format!("@GetMapping(\"/x\")\n{declaration} {{ }}\npublic void next() {{ }}");
        let result = extract_spring(file, &src, 0);
        assert_eq!(result.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), [expected], "{declaration}");
    }
}

// Fork frameworks.test.ts:1247-1259.
#[test]
fn zut_mapping_on_field_or_constructor_does_not_attach_later_method() {
    for declaration in ["private final ItemService service;", "ItemController(ItemService service) { }"] {
        let src = format!("class ItemController {{\n @GetMapping(\"/x\")\n {declaration}\n public String next() {{ return \"next\"; }}\n}}");
        assert!(extract_spring("ItemController.java", &src, 0).references.is_empty());
    }
}

// Fork frameworks-integration.test.ts:663-679,694-728.
#[test]
fn zut_value_and_configuration_properties_emit_binding_nodes_and_references() {
    let src = "@Value(\"${app.cache.enabled:true}\") private boolean enabled;\n@ConfigurationProperties(prefix = \"app.cache\")\nclass CacheProperties {}";
    let result = extract_spring("CacheConfig.java", src, 0);
    assert_eq!(result.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["spring-value:CacheConfig.java:1:app.cache.enabled", "spring-cp:CacheConfig.java:2:app.cache"]);
    assert_eq!(result.nodes.iter().map(|n| n.signature.as_deref()).collect::<Vec<_>>(), [Some("@Value(\"app.cache.enabled\")"), Some("@ConfigurationProperties(\"app.cache\")")]);
    assert_eq!(result.references.iter().map(|r| (r.reference_name.as_str(), r.line, r.column)).collect::<Vec<_>>(), [("app.cache.enabled", 1, 0), ("app.cache:prefix", 2, 0)]);
}

// Fork java.ts:458,473: the width is the match's JavaScript length, UTF-16 units of the source as written; a
// blanked `é` in a comment inside the annotation is one unit there, not one per byte.
#[test]
fn zut_value_binding_width_counts_a_commented_non_ascii_character_once() {
    let result = extract_spring("A.java", "@Value( /* \u{e9} */ \"${a.b}\")\nString x;", 0);
    assert_eq!(
        result.nodes.iter().map(|n| (n.id.as_str(), n.end_column)).collect::<Vec<_>>(),
        [("spring-value:A.java:1:a.b", 25)]
    );
}
